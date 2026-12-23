//! The fingerprint of a text: a SHA-256 of everything that is published. If one letter changes, it changes.

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::ItemText;
use crate::text::tidy;

/// What does not change what an item says: its score, its tests and its review.
const LEFT_OUT: &[&str] = &[
    "score",
    "tested_with",
    "tested_on",
    "tested_hash",
    "reviewed",
    "reviewed_hash",
];

/// `sha256:` and 64 hexadecimal digits, over the canonical JSON (sorted keys) of the front matter and the body.
/// The score, the tests and the review are left out: they do not change what the item says.
pub fn of(item: &ItemText) -> String {
    let mut meta = serde_json::to_value(&item.meta).unwrap_or_default();
    if let Some(fields) = meta.as_object_mut() {
        fields.retain(|name, _| !LEFT_OUT.contains(&name.as_str()));
    }
    let mut json = String::from("{\"body\":");
    canonical(&Value::String(tidy(&item.body)), &mut json);
    json.push_str(",\"meta\":");
    canonical(&meta, &mut json);
    json.push('}');
    format!("sha256:{}", sha256(&json))
}

/// The first 12 digits, without `sha256:`: what people see.
pub fn short(fingerprint: &str) -> &str {
    let digits = fingerprint.strip_prefix("sha256:").unwrap_or(fingerprint);
    digits.get(..12).unwrap_or(digits)
}

/// Whether `given` (whole, or 12 digits or more, with or without `sha256:`) is the fingerprint `real`.
pub fn same(given: &str, real: &str) -> bool {
    let digits = |s: &str| {
        let s = s.trim().to_ascii_lowercase();
        s.strip_prefix("sha256:").map(str::to_owned).unwrap_or(s)
    };
    let (given, real) = (digits(given), digits(real));
    given.len() >= 12 && given.bytes().all(|b| b.is_ascii_hexdigit()) && real.starts_with(&given)
}

/// The first 12 digits of the SHA-256 of a text, with Unix line endings and without blank space around it. Used by
/// `tested_hash` and `translated_from.hash`.
pub fn of_text(text: &str) -> String {
    let mut digits = sha256(&tidy(text));
    digits.truncate(12);
    digits
}

fn sha256(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// JSON without blanks and with the keys sorted at every level: the same content always gives the same text, whatever
/// order `serde_json` keeps its maps in.
fn canonical(value: &Value, out: &mut String) {
    let sep = |i: usize, out: &mut String| {
        if i > 0 {
            out.push(',');
        }
    };
    match value {
        Value::Array(list) => {
            out.push('[');
            for (i, v) in list.iter().enumerate() {
                sep(i, out);
                canonical(v, out);
            }
            out.push(']');
        }
        Value::Object(map) => {
            let mut fields: Vec<_> = map.iter().collect();
            fields.sort_unstable_by_key(|(name, _)| *name);
            out.push('{');
            for (i, (name, v)) in fields.into_iter().enumerate() {
                sep(i, out);
                out.push_str(&Value::from(name.as_str()).to_string());
                out.push(':');
                canonical(v, out);
            }
            out.push('}');
        }
        simple => out.push_str(&simple.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{ItemKind, Lang, Meta};

    fn item() -> ItemText {
        let mut meta = Meta::new(ItemKind::Prompt, "Answer a complaint");
        meta.tags = vec!["complaints".into(), "work".into()];
        ItemText {
            lang: Lang::En,
            meta,
            body: "Write a kind answer.".into(),
        }
    }

    #[test]
    fn it_is_the_sha256_of_a_known_json() {
        let json = r#"{"body":"Write a kind answer.","meta":{"tags":["complaints","work"],"title":"Answer a complaint","type":"prompt"}}"#;
        assert_eq!(of(&item()), format!("sha256:{}", sha256(json)));
        assert_eq!(
            sha256("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn keys_are_sorted_at_every_level() {
        let mut out = String::new();
        canonical(
            &json!({"b": 1, "a": {"d": 2, "c": [3, {"f": null, "e": "\"é\n"}]}}),
            &mut out,
        );
        assert_eq!(out, r#"{"a":{"c":[3,{"e":"\"é\n","f":null}],"d":2},"b":1}"#);
    }

    #[test]
    fn a_letter_or_the_order_of_the_tags_change_it() {
        let real = of(&item());
        let change = |edit: fn(&mut ItemText)| {
            let mut other = item();
            edit(&mut other);
            of(&other)
        };
        assert_ne!(change(|i| i.body.push('.')), real);
        assert_ne!(change(|i| i.meta.title.push('.')), real);
        assert_ne!(change(|i| i.meta.tags.reverse()), real);
        assert_ne!(change(|i| i.meta.permissions = Some(vec![])), real);
        assert_ne!(
            change(|i| drop(i.meta.extra.insert("new".into(), json!(1)))),
            real
        );
        // A field cannot pass for the body, nor the other way round.
        assert_ne!(change(|i| i.body.push_str("\",\"meta\":{}")), real);
    }

    #[test]
    fn score_tests_review_and_line_endings_do_not() {
        let mut other = item();
        other.meta.score = Some(9.5);
        other.meta.tested_with = vec!["x".into()];
        other.meta.tested_on = Some("2026-11-28".into());
        other.meta.tested_hash = Some("a".into());
        other.meta.reviewed = true;
        other.meta.reviewed_hash = Some("b".into());
        assert_eq!(of(&other), of(&item()));

        let mut windows = item();
        windows.body = "\r\na\r\nb\r\n".into();
        let mut unix = item();
        unix.body = "a\nb".into();
        assert_eq!(of(&windows), of(&unix));
    }

    #[test]
    fn the_short_form_is_enough_to_compare() {
        let real = of(&item());
        let twelve = short(&real);
        assert_eq!(twelve, &real[7..19]);
        assert!(same(twelve, &real));
        assert!(same(&format!(" SHA256:{} ", twelve.to_uppercase()), &real));
        assert!(same(&real, &real));
        assert!(!same(&twelve[..11], &real));
        assert!(!same(&format!("{real}0"), &real));
        assert!(
            !same("", &real)
                && !same("sha256:", &real)
                && !same("sha256:zzzzzzzzzzzz", "sha256:zzzzzzzzzzzz")
        );
        assert_eq!(short("abc"), "abc");
        assert_eq!(short("ééééééééé"), "ééééééééé".get(..12).unwrap());
    }

    #[test]
    fn of_text_ignores_line_endings_and_the_edges() {
        let hash = of_text("Hola\nmundo");
        assert_eq!(
            (hash.len(), hash.bytes().all(|b| b.is_ascii_hexdigit())),
            (12, true)
        );
        assert_eq!(of_text("\r\nHola\r\nmundo  \n"), hash);
        assert_ne!(of_text("Hola\nmundo!"), hash);
        assert_eq!(of_text("abc"), "ba7816bf8f01");
    }
}
