//! The keys of a file that is about to leave the computer: in what it says, in what the program that opens it will read,
//! and in its name, which other people see too.

use std::collections::BTreeSet;

use serde_json::Value;

use super::{Secret, find};
use crate::file;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileSecret {
    pub secret: Secret,
    /// It is in the name of the file: changing what the file says does not take it out.
    pub in_name: bool,
}

/// Each key once. `path` is the one of a library: `prompts/meeting-minutes.en.md`.
pub fn find_in_file(path: &str, text: &str) -> Vec<FileSecret> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    let mut add = |in_name: bool, secrets: Vec<Secret>| {
        for secret in secrets {
            if seen.insert(secret.id.clone()) {
                found.push(FileSecret { secret, in_name });
            }
        }
    };
    add(false, find(text));
    add(false, find(&values(path, text)));
    // The name comes from a title, with a hyphen instead of each sign: `ghp-ab3d…` was `ghp_aB3d…`.
    let mut names = find(path);
    if names.is_empty() {
        names = find(&path.replace('-', "_"));
    }
    add(true, names);
    found
}

/// Every text inside the fields of the file, already read, one below the other. Empty when it has no fields, or when
/// they cannot be read: the file was searched as it is anyway.
fn values(path: &str, text: &str) -> String {
    let fields: Option<Value> = match path.rsplit_once('.').map(|(_, end)| end) {
        Some("md") => file::split(text).and_then(|(front, _)| file::from_yaml(front).ok()),
        Some("yaml" | "yml") => file::from_yaml(text).ok(),
        Some("json") => serde_json::from_str(text).ok(),
        _ => None,
    };
    let mut out = String::new();
    if let Some(fields) = &fields {
        collect(fields, &mut out);
    }
    out
}

/// Both readers refuse a file with too many levels.
fn collect(value: &Value, out: &mut String) {
    match value {
        Value::String(text) => add(text, out),
        Value::Array(list) => list.iter().for_each(|v| collect(v, out)),
        Value::Object(fields) => {
            for (name, value) in fields {
                add(name, out);
                collect(value, out);
            }
        }
        _ => {}
    }
}

fn add(text: &str, out: &mut String) {
    out.push_str(text);
    // An empty line: a key is never cut by one, so two values are not taken for one key in two lines.
    out.push_str("\n\n");
}
