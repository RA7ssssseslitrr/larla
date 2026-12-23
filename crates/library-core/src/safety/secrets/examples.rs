//! What tells an example from a real key.

use std::sync::LazyLock;

use regex::Regex;

use super::super::{entropy, pattern};

/// Upper case, lower case and digits together.
pub(super) fn is_mixed(v: &str) -> bool {
    let has = |is: fn(&u8) -> bool| v.bytes().any(|b| is(&b));
    has(u8::is_ascii_uppercase) && has(u8::is_ascii_lowercase) && has(u8::is_ascii_digit)
}

/// Whether a machine made it: words joined with hyphens are the name of something.
pub(super) fn is_made_up(v: &str) -> bool {
    let mut pieces = v.split(['-', '_', '.', '/', ':', '=']);
    // The hyphens of a key can leave no piece of it long enough.
    pieces.any(is_random) || is_jumbled(v, 4)
}

fn is_random(piece: &str) -> bool {
    let has = |is: fn(&u8) -> bool| piece.bytes().any(|b| is(&b));
    let digits_inside = has(u8::is_ascii_digit) && has(u8::is_ascii_alphabetic);
    piece.len() >= 30 || (piece.len() >= 12 && (digits_inside || is_jumbled(piece, 3)))
}

fn is_jumbled(v: &str, least: usize) -> bool {
    let jumps = jumps(v);
    jumps >= least && jumps * 7 >= v.len()
}

/// How many times a small letter, a capital and a digit are together in a way that words are not: `GridSearch` and
/// `apiKeyFromVault` have none. Without capitals there are none either, because the name of a file does not have them.
fn jumps(v: &str) -> usize {
    #[derive(Clone, Copy, PartialEq)]
    enum Kind {
        Small,
        Capital,
        Digit,
        Other,
    }
    use Kind::{Capital, Digit, Other, Small};
    let kinds: Vec<Kind> = v
        .bytes()
        .map(|b| match b {
            b'a'..=b'z' => Small,
            b'A'..=b'Z' => Capital,
            b'0'..=b'9' => Digit,
            _ => Other,
        })
        .collect();
    if !kinds.contains(&Capital) {
        return 0;
    }
    let at = |i: Option<usize>| i.and_then(|i| kinds.get(i)).copied().unwrap_or(Other);
    (1..kinds.len())
        .filter(|&i| match (kinds[i - 1], kinds[i]) {
            (Other, _) | (_, Other) => false,
            // Another word starts here, or it goes on after its capital.
            (Small, Capital) => [i + 1, i + 2].iter().any(|n| at(Some(*n)) != Small),
            (Capital, Small) => matches!(at(i.checked_sub(2)), Capital | Digit),
            (a, b) => a != b,
        })
        .count()
}

/// `op://vault/item`: where the key is.
pub(super) fn is_place(v: &str) -> bool {
    let scheme = v.split_once("://").map(|(scheme, _)| scheme);
    scheme.is_some_and(|s| s.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// Whether a token (`eyJ….eyJ….…`) says that it is the key of the server of a Supabase project. Only its middle part is
/// read. The one that goes in a page says `anon`, and that one is made to be seen.
pub(super) fn is_service_role(token: &str) -> bool {
    let mut parts = token.split('.').skip(1);
    let (Some(middle), Some(signature)) = (parts.next(), parts.next()) else {
        return false;
    };
    let said = from_base64_url(middle)
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
    said.is_some_and(|v| v["role"] == "service_role") && !looks_like_example(signature)
}

fn from_base64_url(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut bits, mut have) = (0u32, 0);
    for b in text.bytes() {
        let six = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        };
        bits = (bits << 6) | u32::from(six);
        have += 6;
        if have >= 8 {
            have -= 8;
            out.push((bits >> have) as u8);
            bits &= (1 << have) - 1;
        }
    }
    Some(out)
}

pub(super) fn password_in(address: &str) -> Option<&str> {
    let (_, rest) = address.split_once("://")?;
    let (_, rest) = rest.split_once(':')?;
    rest.split_once('@').map(|(password, _)| password)
}

/// A password that is only a word of an example, or the name of the place where the real one is.
pub(super) fn is_weak(p: &str) -> bool {
    const COMMON: &[&str] = &[
        "password",
        "passwort",
        "contraseña",
        "contrasena",
        "contrasenia",
        "senha",
        "pass",
        "secret",
        "clave",
        "chave",
        "admin",
        "root",
        "postgres",
        "changeme",
        "token",
    ];
    const WHOSE: &[&str] = &["minha", "sua", "your", "my", "mi", "tu", "su"];
    // `$DB_PASSWORD` and `%(password)s`. A password can also have a `$`, or start with it.
    static PLACE: LazyLock<Regex> = LazyLock::new(|| {
        pattern(
            r"^(?:\$[A-Z_][A-Z0-9_]*|\$(?i:[a-z0-9_]*(?:pass|pwd|secret|token|key)[a-z0-9_]*)|%\([A-Za-z_]+\)s)$",
        )
    });
    let whole = p.to_lowercase();
    // `password1` is of a lesson; `admin2024` can be of a server.
    let word = whole.trim_end_matches(|c: char| c.is_ascii_digit());
    let word = if whole.len() - word.len() > 3 {
        &whole
    } else {
        word
    };
    let word = WHOSE
        .iter()
        .find_map(|w| word.strip_prefix(w))
        .map_or(word, |rest| rest.trim_start_matches(['_', '-']));
    COMMON.contains(&word) || PLACE.is_match(p)
}

/// Whether a value is a placeholder and not a real key.
pub(crate) fn looks_like_example(value: &str) -> bool {
    looks_like_example_from(value, 3.0)
}

pub(crate) fn looks_like_example_from(value: &str, min_entropy: f64) -> bool {
    static WORDS: LazyLock<Regex> = LazyLock::new(|| {
        pattern(concat!(
            r"(?i)x{4,}|\*{3,}|\.{3}|…|[<>{}]|_here|(?:tu|sua?)[_-]?(?:clave|chave|key|token|senha)",
            r"|your[_-]?(?:api[_-]?)?(?:key|token|secret|password)|example|ejemplo|exemplo|placeholder|redacted|dummy|fake|sample",
            r"|muestra|abcdef|123456|reemplaza|substitua|replace|insert[_-]|change[_-]?me",
        ))
    });
    // The tokens of the documentation of GitHub.
    static KNOWN: LazyLock<Regex> =
        LazyLock::new(|| pattern(r"(?i)16c7e42f292c6912|1b4a2e77838347a7"));
    // What goes before the random part: `sk-ant-api03-`. A key can also have hyphens inside, and those pieces count.
    static START: LazyLock<Regex> =
        LazyLock::new(|| pattern(r"^[A-Za-z]{1,10}[_-](?:[a-z0-9]{1,8}[_-]){0,3}"));
    // A real key can have one of these words beside it: `…-example`.
    let is_real_beside = || {
        let rest = WORDS.replace_all(value, " ");
        let mut pieces = rest.split(|c: char| !c.is_ascii_alphanumeric());
        pieces.any(|p| p.len() >= 24 && is_random(p) && entropy(p) >= 3.5)
    };
    KNOWN.is_match(value)
        || (WORDS.is_match(value) && !is_real_beside())
        || entropy(&value[START.find(value).map_or(0, |m| m.end())..]) < min_entropy
}
