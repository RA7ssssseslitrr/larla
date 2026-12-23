//! What leaves for an AI, and so for the company behind it. Every answer of the connector goes out through here, and each
//! function names every field: a new one does not compile until somebody decides what to do with it.

use app_shared::ItemDetail;
use library_core::safety::{self, secrets};
use library_core::{BasedOn, Permission, fingerprint, text};
use library_mcp::{Access, Line, OpenLibrary, Page, Reading, Refusal, Saved, SupportFile};
use serde_json::{Value, json};

/// Without what a person does not see, and with the secret keys covered. The person can have a key in a library that nobody
/// else sees, and an AI has no use for it.
pub fn handed(text: &str) -> String {
    secrets::covered_text(&safety::for_ai(text))
}

/// What an AI says to correct an item, to show that it read the text of now: its fingerprint. When something was not given,
/// it is the one of what was given: with the other, an AI could try short keys at its leisure until one gives the same.
pub fn mark(item: &ItemDetail) -> String {
    let whole = json!([item.meta, item.body]);
    let given = each_text(&whole);
    if given == whole {
        item.fingerprint.clone()
    } else {
        fingerprint::of_text(&given.to_string())
    }
}

fn each_text(value: &Value) -> Value {
    match value {
        Value::String(text) => Value::String(handed(text)),
        Value::Array(all) => all.iter().map(each_text).collect(),
        Value::Object(all) => {
            let field = |(name, value): (&String, &Value)| (name.clone(), each_text(value));
            Value::Object(all.iter().map(field).collect())
        }
        _ => value.clone(),
    }
}

fn maybe(text: Option<String>) -> Option<String> {
    text.map(|t| handed(&t))
}

fn each(texts: Vec<String>) -> Vec<String> {
    texts.iter().map(|t| handed(t)).collect()
}

pub fn access(a: Access) -> Access {
    let Access {
        libraries,
        write_to,
        language,
    } = a;
    let open = |l: OpenLibrary| {
        let OpenLibrary {
            id,
            name,
            description,
            items,
            trusted,
        } = l;
        OpenLibrary {
            name: handed(&name),
            description: handed(&description),
            id,
            items,
            trusted,
        }
    };
    Access {
        libraries: libraries.into_iter().map(open).collect(),
        write_to,
        language,
    }
}

pub fn page(p: Page) -> Page {
    let Page { items, total } = p;
    Page {
        items: items.into_iter().map(line).collect(),
        total,
    }
}

/// `id` is how the AI asks for the item later, so it stays as it is.
pub fn line(l: Line) -> Line {
    let Line {
        id,
        kind,
        title,
        description,
        category,
        level,
        country,
        lang,
        langs,
        library,
        trusted,
        by_ai,
        warnings,
    } = l;
    Line {
        title: handed(&title),
        description: handed(&description),
        category: maybe(category),
        country: maybe(country),
        library: handed(&library),
        warnings: each(warnings),
        id,
        kind,
        level,
        lang,
        langs,
        trusted,
        by_ai,
    }
}

pub fn reading(r: Reading) -> Reading {
    let Reading {
        line: of_list,
        text: body,
        help,
        blanks,
        author,
        license,
        origin,
        link,
        trigger,
        based_on,
        permissions,
        ai_generated,
        reviewed,
        searches,
        tags,
        fingerprint,
        version,
        files,
    } = r;
    let body = handed(&body);
    // The AI asks the person for what it sees in the text, so the names are the ones that are there now.
    let mut names = text::blanks(&body);
    for name in each(blanks) {
        if !names.contains(&name) && body.contains(&name) {
            names.push(name);
        }
    }
    Reading {
        line: line(of_list),
        blanks: names,
        text: body,
        help: handed(&help),
        author: maybe(author),
        origin: maybe(origin),
        link: maybe(link),
        trigger: maybe(trigger),
        based_on: based_on.map(original),
        permissions: permissions.map(|all| all.iter().map(permission).collect()),
        searches: each(searches),
        tags: each(tags),
        files: each(files),
        license: maybe(license),
        ai_generated,
        reviewed,
        fingerprint,
        version,
    }
}

fn original(b: BasedOn) -> BasedOn {
    let BasedOn {
        title,
        author,
        library,
        path,
        fingerprint,
        license,
    } = b;
    BasedOn {
        title: handed(&title),
        author: handed(&author),
        library: handed(&library),
        path: handed(&path),
        fingerprint: handed(&fingerprint),
        license: maybe(license),
    }
}

pub fn permission(p: &Permission) -> Permission {
    let Permission { id, purpose, sites } = p;
    Permission {
        id: *id,
        purpose: handed(purpose),
        sites: sites.iter().map(|s| handed(s)).collect(),
    }
}

pub fn support(f: SupportFile) -> SupportFile {
    let SupportFile { text, warnings } = f;
    SupportFile {
        text: handed(&text),
        warnings: each(warnings),
    }
}

pub fn saved(s: Saved) -> Saved {
    let Saved {
        line: of_list,
        fingerprint,
        version,
    } = s;
    Saved {
        line: line(of_list),
        fingerprint,
        version,
    }
}

pub fn refusal(r: Refusal) -> Refusal {
    match r {
        Refusal::Invalid { field, code } => Refusal::Invalid {
            field: handed(&field),
            code: handed(&code),
        },
        Refusal::NotSeenWhole { field } => Refusal::NotSeenWhole {
            field: handed(&field),
        },
        Refusal::Failed(why) => Refusal::Failed(handed(&why)),
        Refusal::Closed
        | Refusal::ReadOnly
        | Refusal::NotFound
        | Refusal::ChangedMeanwhile
        | Refusal::TooMany(_) => r,
    }
}
