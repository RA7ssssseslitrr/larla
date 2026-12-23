//! What the check of the secret keys promises: a key is found however it is written, it is covered where it really is,
//! and saying once that it is an example is enough. The keys are invented.

use std::fs;
use std::path::{Path, PathBuf};

use library_core::safety::secrets::{self, Secret};
use library_core::safety::{for_ai, personal};

const GITHUB: &str = "ghp_aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY3zA5";
const ANTHROPIC: &str = "sk-ant-api03-aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY3zA5aB3dE5fG7hJ9kL1mAA";
/// The middle part says `"role":"service_role"`: it opens the whole database.
const SERVICE_ROLE: &str = concat!(
    "eyJhbGciOiJIUzI1NiJ9.",
    "eyJpc3MiOiJzdXBhYmFzZSIsInJvbGUiOiJzZXJ2aWNlX3JvbGUifQ.",
    "k3Jx9QpL2vRt7ZwNb8YcH4mSk3Jx9QpL2vRt7ZwNb8Y"
);
/// The same with `"role":"anon"`, which is made to be seen.
const ANON: &str = concat!(
    "eyJhbGciOiJIUzI1NiJ9.",
    "eyJpc3MiOiJzdXBhYmFzZSIsInJvbGUiOiJhbm9uIn0.",
    "k3Jx9QpL2vRt7ZwNb8YcH4mSk3Jx9QpL2vRt7ZwNb8Y"
);

fn one(text: &str) -> Secret {
    let found = secrets::find(text);
    assert_eq!(found.len(), 1, "{text}: {found:?}");
    found[0].clone()
}

/// Ways to write these two keys that somebody or some program undoes later.
fn spellings() -> Vec<(&'static str, &'static str, String)> {
    let (g, a) = (GITHUB, ANTHROPIC);
    let numbers = |key: &str| key.chars().map(|c| format!("&#{};", c as u32)).collect();
    let percent = |key: &str| key.bytes().map(|b| format!("%{b:02X}")).collect();
    let unicode = |key: &str| {
        key.chars()
            .map(|c| format!("\\u{:04x}", c as u32))
            .collect()
    };
    let cut = |key: &str, at: usize, with: &str| format!("{}{with}{}", &key[..at], &key[at..]);
    vec![
        ("line break of JSON", g, format!("\\n{g}")),
        ("tab of JSON", a, format!("\\t{a}")),
        ("line break of Windows", a, format!("\\r\\n{a}\\r\\n")),
        ("line separator of YAML", g, format!("the key:\\L{g}\\N")),
        (
            "JSON inside JSON",
            a,
            format!(r#"{{\"text\": \"Use:\\n{a}\"}}"#),
        ),
        ("Markdown", g, g.replace('_', "\\_")),
        ("Markdown with hyphens", a, a.replace('-', "\\-")),
        ("entity", g, g.replace('_', "&#95;")),
        ("entity with a name", g, g.replace('_', "&lowbar;")),
        ("every letter as an entity", a, numbers(a)),
        ("every letter as a percentage", g, percent(g)),
        ("every letter as an escape", g, unicode(g)),
        ("in an address", g, format!("token%3D{g}%26x")),
        ("after a low line", g, format!("my_{g}")),
        ("zero width space", g, cut(g, 20, "\u{200B}")),
        ("soft hyphen", g, cut(g, 20, "\u{AD}")),
        ("zero width near the start", a, cut(a, 12, "\u{200B}")),
        ("zero width as an escape", a, cut(a, 30, "\\u200b")),
        ("cut line of a terminal", a, cut(a, 30, "\\\n    ")),
        ("two lines", g, cut(g, 20, "\n")),
        ("two lines of a quote", g, cut(g, 22, "\r\n> ")),
    ]
}

#[test]
fn a_key_is_found_however_it_is_written() {
    for (what, _, text) in spellings() {
        for text in [text.clone(), format!("Before «é»: {text} and after.")] {
            assert_eq!(secrets::find(&text).len(), 1, "{what}: {text}");
        }
    }
}

#[test]
fn one_answer_is_enough_for_all_the_spellings_of_a_key() {
    for (what, key, text) in spellings() {
        let (plain, found) = (one(key), one(&text));
        assert_eq!(found.id, plain.id, "{what}");
        assert_eq!(found.covered, plain.covered, "{what}");
        assert_eq!(found.provider, plain.provider, "{what}");
    }
    // Also a whole block, which each format cuts and indents in its own way.
    let block = private_key();
    let id = one(&block).id;
    assert_eq!(one(&block.replace('\n', "\\n")).id, id);
    assert_eq!(one(&block.replace('\n', "\r\n    ")).id, id);
}

#[test]
fn a_key_is_covered_where_it_really_is() {
    for (what, key, text) in spellings() {
        let text = format!("Before «é»: {text} — after.");
        let covered = secrets::covered_text(&text);
        assert!(covered.starts_with("Before «é»: "), "{what}: {covered}");
        assert!(covered.ends_with(" — after."), "{what}: {covered}");
        assert!(covered.contains('…'), "{what}: {covered}");
        // Nothing of the end of the key is left, in any spelling.
        assert_eq!(secrets::find(&covered), [], "{what}: {covered}");
        assert!(
            !covered.contains(&key[key.len() - 6..]),
            "{what}: {covered}"
        );
        assert!(covered.len() < 90, "{what}: {covered}");
    }
    let text = format!("«é» \\n{GITHUB}, the end");
    assert_eq!(one(&text).at, text.find("ghp_").unwrap());
    // What an AI receives goes through the same door.
    let json = format!(r#"{{"text": "Use this:\n{ANTHROPIC}"}}"#);
    let ai = secrets::covered_text(&for_ai(&json));
    assert!(!ai.contains("5fG7hJ9"), "{ai}");
}

#[test]
fn two_keys_one_after_the_other_are_two_keys() {
    let other = "ghp_Zx9Yw8Vu7Ts6Rq5Po4Nm3Lk2Ji1Hg0Fe9Dc8";
    for between in ["\n", "\\n", "\\\\n", " ", "%0A", "&#10;"] {
        let text = format!("{GITHUB}{between}{other}");
        let ids: Vec<_> = secrets::find(&text).into_iter().map(|s| s.id).collect();
        assert_eq!(ids, [one(GITHUB).id, one(other).id], "{text}");
    }
}

fn private_key() -> String {
    format!(
        "-----BEGIN PRIVATE KEY-----\n{}\n{}\n-----END PRIVATE KEY-----",
        "MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC7VJTUt9Us8cKj",
        "MzEfYyjiWA4R4/M2bS1GB4t7NXp98C3SC6dVMvDuictGeurT8jNbvJZHtCSuYEvu"
    )
}

#[test]
fn the_keys_that_open_a_whole_service_are_known() {
    let secret = "wJalrXUtnFEMIK7MDENGbPxRfiCYzzQzKEY1234a";
    let account =
        "Zm9vYmFyYmF6cXV4MTIzNDU2Nzg5MGFiY2RlZmdoaWprbG1ub3BxcnN0dXZ3eHl6QUJDREVGR0hJSktMTU5PUA==";
    let putty = concat!(
        "PuTTY-User-Key-File-3: ssh-ed25519\nEncryption: none\nComment: ana@home\nPublic-Lines: 2\n",
        "AAAAC3NzaC1lZDI1NTE5AAAAIHk1c2Vqd0Q3Zk9wVmJ4UmtMbU5xUzJ0V3V2WHl6\nQTFCMkMz\nPrivate-Lines: 1\n",
        "AAAAIG9QcVJzVHVWd1h5WjAxMjM0NTY3ODlhYkNkRWZHaElq\n",
        "Private-MAC: 9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08",
    );
    for (text, provider) in [
        (SERVICE_ROLE.to_owned(), "Supabase service_role key"),
        (
            format!("SUPABASE_SERVICE_ROLE_KEY={SERVICE_ROLE}"),
            "Supabase service_role key",
        ),
        (
            format!(
                "DefaultEndpointsProtocol=https;AccountName=acme;AccountKey={account};EndpointSuffix=x"
            ),
            "Azure account key",
        ),
        (
            format!("\"AccountKey\": \"{account}\""),
            "Azure account key",
        ),
        (
            format!(
                "Endpoint=sb://a/;SharedAccessKeyName=Root;SharedAccessKey={}",
                &account[..44]
            ),
            "Azure account key",
        ),
        (
            format!("\"SecretAccessKey\": \"{secret}\""),
            "AWS secret key",
        ),
        (format!("secretAccessKey: '{secret}'"), "AWS secret key"),
        (
            format!("<SecretAccessKey>{secret}</SecretAccessKey>"),
            "AWS secret key",
        ),
        (putty.to_owned(), "private key"),
        (
            "https://ana:gT7x9Qm2Lp@git.acme.dev/repo.git".to_owned(),
            "password in an address",
        ),
        (
            "https://ana:QuietRiverLantern@git.acme.dev/repo.git".to_owned(),
            "password in an address",
        ),
        (
            "redis://:gT7x9Qm2Lp@cache.acme.dev:6379".to_owned(),
            "database password",
        ),
    ] {
        assert_eq!(one(&text).provider, provider, "{text}");
        let written = serde_json::to_string(&text).unwrap();
        assert_eq!(one(&written).id, one(&text).id, "{written}");
    }
    assert!(!secrets::covered_text(putty).contains("Wd1h5WjAx"));
}

#[test]
fn what_is_made_to_be_seen_is_not_a_key() {
    for text in [
        // An ordinary session token, or the key that goes in the page, is not one that opens everything.
        ANON,
        "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.k3Jx9QpL2vRt7ZwNb8YcH4mSk3Jx9QpL2vRt7Zw",
        // Its middle part cannot be read.
        "eyJhbGciOiJIUzI1NiJ9.eyJyb2xlIjoic2VydmljZV9yb2xl!!.k3Jx9QpL2vRt7ZwNb8YcH4mS",
        "eyJhbGciOiJIUzI1NiJ9.eyJzZXJ2aWNlX3JvbGV9yb2xlIn0.k3Jx9QpL2vRt7ZwNb8YcH4mSk3Jx9Q",
        // The account of the Azure emulator, the same for everybody.
        "AccountKey=Eby8vdM02xNOcqFlqUwJPLlmEtlCDXJ1OUzFT50uSRZ6IFsuFq2UVErCz4I6tq/K1SZFPTOtr/KBHBeksoGMGw==;",
        "AccountKey=<your account key>",
        "SecretAccessKey: the key that you see only once when you create it",
        "Open the file: its first line says PuTTY-User-Key-File-3: ssh-ed25519 and then Private-Lines: 1",
        "https://user:password@example.com",
        "https://usuario:tu_clave@servidor.com",
        "https://user:YourPassword@host.com/a",
        "C:\\new\\table\\notes",
        "100%25 of ghp\\_tokens start like this",
        "sk-guide-to-2026-planning-and-more-ideas-for-teams",
        "The keys of GitHub start with ghp_\nAnd2then there are more things",
    ] {
        assert_eq!(secrets::find(text), [], "{text}");
        assert_eq!(secrets::covered_text(text), text);
    }
    // Something is still said about a session token, as personal data; a key is not said twice.
    assert_eq!(personal::find(ANON)[0].kind, "session_token");
    assert_eq!(personal::find(SERVICE_ROLE), []);
}

fn files(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn there_are_no_false_alarms_in_the_real_library() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut all = Vec::new();
    files(&here.join("../../library"), &mut all);
    files(&here.join("tests/data"), &mut all);
    assert!(all.len() > 191, "{}", all.len());
    for path in all {
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(secrets::find(&text), [], "{}", path.display());
        assert_eq!(secrets::covered_text(&text), text, "{}", path.display());
        let place = path.to_str().unwrap();
        let place = &place[place.rfind("library/").unwrap_or(0)..];
        assert_eq!(secrets::find_in_file(place, &text), [], "{place}");
    }
}

fn in_file(path: &str, text: &str) -> Vec<(String, bool)> {
    secrets::find_in_file(path, text)
        .into_iter()
        .map(|f| (f.secret.id, f.in_name))
        .collect()
}

#[test]
fn a_key_is_found_in_every_field_of_a_file() {
    let id = one(ANTHROPIC).id;
    let value =
        serde_json::to_string(&format!("The key of the service is:\n{ANTHROPIC}\u{2028}")).unwrap();
    let value = value.replace('\u{2028}', "\\L");
    for front in [
        format!("title: {value}\ndescription: x"),
        format!("title: x\ndescription: {value}"),
        format!("title: x\ntriggers:\n  - a\n  - {value}"),
        format!("title: x\nvariables:\n  - name: a\n    description: {value}"),
        format!("title: x\na_field_of_a_newer_version:\n  inside: [{value}]"),
        // Cut in two lines, as YAML allows between quotes.
        format!(
            "title: x\ndescription: \"{}\\\n  {}\"",
            &ANTHROPIC[..30],
            &ANTHROPIC[30..]
        ),
    ] {
        let text = format!("---\n{front}\n---\nText.\n");
        assert_eq!(
            in_file("prompts/a.en.md", &text),
            [(id.clone(), false)],
            "{text}"
        );
        assert_eq!(
            in_file("library.yaml", &front),
            [(id.clone(), false)],
            "{front}"
        );
    }
    let json = format!("{{\"a\": [{{\"b\": {}}}]}}", value.replace("\\L", "\\n"));
    assert_eq!(
        in_file("skills/a/export.json", &json),
        [(id.clone(), false)]
    );
    assert_eq!(in_file("skills/a/notes.txt", ANTHROPIC), [(id, false)]);
    // What cannot be read is searched as it is.
    assert_eq!(
        in_file("skills/a/broken.json", &format!("{{ {GITHUB}")).len(),
        1
    );
}

#[test]
fn a_key_in_the_name_of_a_file_is_found() {
    for path in [
        format!("skills/voice/{GITHUB}.txt"),
        // Made from a title.
        format!(
            "prompts/use-{}.en.md",
            GITHUB.to_lowercase().replace('_', "-")
        ),
        "prompts/sk-3f9a1c7e5b2d8f4a6c0e9b7d3f1a5c8e.en.md".to_owned(),
    ] {
        let found = in_file(&path, "Nothing.");
        assert_eq!(found.len(), 1, "{path}");
        assert!(found[0].1, "{path}");
    }
    // Said once when it is in both places.
    let both = in_file(&format!("skills/voice/{GITHUB}.txt"), GITHUB);
    assert_eq!(both, [(one(GITHUB).id, false)]);
}

/// Pieces of keys, of escapes and of letters of several bytes, in any order.
#[test]
fn no_mixture_stops_the_program_or_shows_a_key() {
    let block = format!("\n{}", private_key());
    let pieces = [
        GITHUB,
        ANTHROPIC,
        SERVICE_ROLE,
        &block,
        &GITHUB[..20],
        &GITHUB[20..],
        "OPENAI_API_KEY=",
        "AccountKey=",
        "https://ana:",
        "@host.dev/",
        "\\",
        "\\n",
        "\\\\n",
        "\\u200b",
        "\\u",
        "\\x4",
        "&#95;",
        "&#",
        ";",
        "&amp;",
        "%5F",
        "%",
        "%2",
        "\u{200B}",
        "\u{AD}",
        "👨\u{200D}",
        "é",
        "日本",
        "\n",
        "\r\n> ",
        " ",
        "_",
        "\"",
        "\u{2028}",
        "\n-----BEGIN ",
        "\nPrivate-Lines: 1\n",
    ];
    let mut x: u64 = 0x2545_F491_4F6C_DD1D;
    for _ in 0..3000 {
        let mut text = String::new();
        for _ in 0..12 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            text.push_str(pieces[(x % pieces.len() as u64) as usize]);
        }
        let found = secrets::find(&text);
        assert!(found.is_sorted_by_key(|s| s.at), "{text}");
        let covered = secrets::covered_text(&text);
        assert!(!found.is_empty() || covered == text);
        for key in [ANTHROPIC, GITHUB] {
            for (at, _) in covered.match_indices(key) {
                // Glued to a word it is not a key.
                let before = covered[..at].chars().next_back();
                assert!(
                    before.is_some_and(|c| c.is_ascii_alphanumeric()),
                    "{text}\n{covered}"
                );
            }
        }
    }
}
