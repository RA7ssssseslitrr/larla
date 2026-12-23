//! The tools, as an AI sees them. The descriptions cost context in every conversation, so each word counts.

use library_core::categories::CATEGORIES;
use library_core::checks::{MAX_DESCRIPTION, MAX_TAGS, MAX_TITLE, SEARCHES};
use library_core::permissions::{MAX_PURPOSE, MAX_SITES};
use library_core::{ItemKind, Lang, Level, PermissionId};
use rmcp::model::{Tool, ToolAnnotations};
use serde_json::{Map, Value, json};

/// There is no tool that deletes: a person does that in the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    SearchLibrary,
    GetItem,
    ReadSupportFile,
    ListCategories,
    ListLibraries,
    CreateItem,
    CorrectItem,
}

pub const DEFAULT_RESULTS: u32 = 10;
pub const MAX_RESULTS: u32 = 20;
/// Letters of a text that an AI writes. A longer one is only edited by a person.
pub const MAX_WRITTEN: usize = 200_000;
pub const MAX_TAG: usize = 60;
pub const MAX_SEARCH: usize = 200;
/// The longest description of a skill in the standard format, which is what `trigger` becomes.
pub const MAX_TRIGGER: usize = 1024;
pub const MAX_ADDRESS: usize = 2000;

impl Order {
    pub const ALL: [Order; 7] = [
        Order::SearchLibrary,
        Order::GetItem,
        Order::ReadSupportFile,
        Order::ListCategories,
        Order::ListLibraries,
        Order::CreateItem,
        Order::CorrectItem,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Order::SearchLibrary => "search_library",
            Order::GetItem => "get_item",
            Order::ReadSupportFile => "read_support_file",
            Order::ListCategories => "list_categories",
            Order::ListLibraries => "list_libraries",
            Order::CreateItem => "create_item",
            Order::CorrectItem => "correct_item",
        }
    }

    pub fn named(name: &str) -> Option<Order> {
        Order::ALL.into_iter().find(|o| o.name() == name)
    }

    pub const fn writes(self) -> bool {
        matches!(self, Order::CreateItem | Order::CorrectItem)
    }

    /// What people read when their AI program asks whether to let it, so an item is a text here too.
    const fn title(self) -> &'static str {
        match self {
            Order::SearchLibrary => "Search the library",
            Order::GetItem => "Read a text",
            Order::ReadSupportFile => "Read a file of a skill",
            Order::ListCategories => "List the topics",
            Order::ListLibraries => "List the libraries",
            Order::CreateItem => "Save a new text",
            Order::CorrectItem => "Correct a text",
        }
    }

    const fn description(self) -> &'static str {
        match self {
            Order::SearchLibrary => {
                "Search the user's libraries. It understands ordinary phrases, synonyms and typos in English, Spanish, \
                 Portuguese and Japanese. It gives a short card of each item: use get_item for its text."
            }
            Order::GetItem => {
                "Get an item: its text ready to use, the blanks to ask the user for, how to use it, where it comes from, \
                 its license, what it needs and its warnings. A long text comes in parts."
            }
            Order::ReadSupportFile => {
                "Read one of the text files that come with a skill (`files` in get_item)."
            }
            Order::ListCategories => "List the categories in use and how many items each one has.",
            Order::ListLibraries => {
                "List the libraries that the user opened to you, which ones they trust and where you can write."
            }
            Order::CreateItem => {
                "Save a new item in the library that the user chose for AIs. Only when the user asks for it. It stays \
                 marked as made with AI. If something is wrong, nothing is saved and it says what to fix."
            }
            Order::CorrectItem => {
                "Correct an item of the library where you can write. Only when the user asks for it. Call get_item first. \
                 The fields are those of create_item: what you leave out does not change, and the version before is \
                 kept."
            }
        }
    }

    /// The arguments, in the form of JSON Schema.
    pub fn arguments(self) -> Map<String, Value> {
        rmcp::model::object(match self {
            Order::SearchLibrary => json!({
                "text": text("What the user wants to achieve, in ordinary words. Empty: everything."),
                "type": { "type": "string", "enum": words(ItemKind::ALL) },
                "category": text("From list_categories."),
                "library": text("An id from list_libraries. Without it, all of them."),
                "lang": lang("Preferred language. Without it, the user's."),
                "limit": { "type": "integer", "minimum": 1, "maximum": MAX_RESULTS, "default": DEFAULT_RESULTS },
                "offset": more(),
            }),
            Order::GetItem => json!({
                "id": text("From search_library."),
                "lang": lang("Preferred language. Without it, the user's."),
                "offset": more(),
            }),
            Order::ReadSupportFile => json!({
                "id": text("The skill."),
                "file": text("As `files` gives it."),
                "offset": more(),
            }),
            Order::ListCategories => json!({
                "library": text("An id from list_libraries. Without it, all of them."),
                "type": { "type": "string", "enum": words(ItemKind::ALL) },
            }),
            Order::ListLibraries => json!({}),
            Order::CreateItem => {
                let mut arguments = details();
                arguments["type"] = json!({
                    "type": "string",
                    "enum": words(ItemKind::ALL),
                    "description": "prompt: a text to paste in an AI. process: steps for a person. skill: instructions \
                                    that an AI loads when it needs them. agent: an AI with a role. guide: an \
                                    explanation. plugin: an extension that lives in another place. flow: an automation \
                                    (n8n, Make, Zapier) explained in steps.",
                });
                arguments["lang"] = lang("The language of the text.");
                arguments["text"] = text(
                    "Markdown. Write what changes each time as {{blank_name}}. A last section \"## How to use it\" is \
                     for the user and is not copied. A process has the headings Goal, Before you start, Step 1, 2… and \
                     How to know it worked, with ## and in its language. A flow is explained: do not paste its \
                     exported file.",
                );
                arguments["based_on"] =
                    text("If it is the user's own version of another item, the id of that one.");
                arguments
            }
            Order::CorrectItem => {
                let mut arguments = details();
                // create_item explains them, and it is always listed together with this one.
                if let Some(all) = arguments.as_object_mut() {
                    for argument in all.values_mut().filter_map(Value::as_object_mut) {
                        argument.remove("description");
                    }
                }
                arguments["id"] = text("The item.");
                arguments["fingerprint"] = text("The one that get_item gave.");
                arguments["lang"] =
                    lang("Which of its languages to correct. Without it, the user's.");
                arguments["text"] =
                    text("The whole new text. If you leave out its help section, it stays.");
                arguments
            }
        })
    }

    const fn needs(self) -> &'static [&'static str] {
        match self {
            Order::GetItem => &["id"],
            Order::ReadSupportFile => &["id", "file"],
            Order::CreateItem => &["type", "title", "description", "lang", "text"],
            Order::CorrectItem => &["id", "fingerprint"],
            Order::SearchLibrary | Order::ListCategories | Order::ListLibraries => &[],
        }
    }

    pub fn tool(self) -> Tool {
        let mut schema = Map::new();
        schema.insert("type".into(), json!("object"));
        schema.insert("properties".into(), Value::Object(self.arguments()));
        if !self.needs().is_empty() {
            schema.insert("required".into(), json!(self.needs()));
        }
        schema.insert("additionalProperties".into(), json!(false));
        let hints = ToolAnnotations::new()
            .read_only(!self.writes())
            // Every version is kept, and a correction of a text that has changed is refused: the same one twice does
            // nothing the second time.
            .destructive(false)
            .idempotent(self != Order::CreateItem)
            .open_world(false);
        Tool::new(self.name(), self.description(), schema)
            .with_title(self.title())
            .with_annotations(hints)
    }
}

fn text(description: &str) -> Value {
    json!({ "type": "string", "description": description })
}

fn lang(description: &str) -> Value {
    json!({ "type": "string", "enum": words(Lang::ALL), "description": description })
}

fn more() -> Value {
    json!({ "type": "integer", "minimum": 0, "description": "To go on: the `next_offset` of the answer before." })
}

fn words<T: ToString>(all: &[T]) -> Vec<String> {
    all.iter().map(T::to_string).collect()
}

/// What can be said when an item is made and changed later.
fn details() -> Value {
    json!({
        "title": { "type": "string", "maxLength": MAX_TITLE },
        "description": { "type": "string", "maxLength": MAX_DESCRIPTION, "description": "One or two sentences: what it is for." },
        "category": { "type": "string", "enum": CATEGORIES },
        "level": { "type": "string", "enum": words(Level::ALL) },
        "tags": { "type": "array", "items": { "type": "string" }, "maxItems": MAX_TAGS },
        "searches": {
            "type": "array", "items": { "type": "string" }, "maxItems": SEARCHES.end(),
            "description": "3 to 5 ways in which somebody would look for it.",
        },
        "country": text("Only for legal, tax and employment: the code of the country, like ES."),
        "link": text("The https address where a plugin (required) or a flow lives."),
        "trigger": text("Skills (required): when an AI should use it."),
        "permissions": {
            "type": "array",
            "description": "Skills, agents, plugins and flows (required): everything they can do in the computer and the \
                            accounts of who uses them. Empty if they only give instructions.",
            "items": {
                "type": "object",
                "properties": {
                    "id": { "type": "string", "enum": words(PermissionId::ALL) },
                    "purpose": { "type": "string", "maxLength": MAX_PURPOSE, "description": "Why, in one sentence." },
                    "sites": {
                        "type": "array", "items": { "type": "string" }, "maxItems": MAX_SITES,
                        "description": "Only for internet: example.com",
                    },
                },
                "required": ["id", "purpose"],
                "additionalProperties": false,
            },
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_say_the_truth() {
        for order in Order::ALL {
            let hints = order.tool().annotations.unwrap();
            assert_eq!(hints.read_only_hint, Some(!order.writes()), "{order:?}");
            assert_eq!(hints.destructive_hint, Some(false));
            assert_eq!(hints.open_world_hint, Some(false));
            assert_eq!(hints.idempotent_hint, Some(order != Order::CreateItem));
        }
    }

    #[test]
    fn nothing_deletes() {
        for order in Order::ALL {
            assert_eq!(Order::named(order.name()), Some(order));
            assert!(
                !["delete", "remove", "erase"]
                    .iter()
                    .any(|w| order.name().contains(w))
            );
        }
        assert_eq!(Order::named("delete_item"), None);
    }

    #[test]
    fn what_is_needed_is_among_the_arguments() {
        for order in Order::ALL {
            let arguments = order.arguments();
            assert!(order.needs().iter().all(|n| arguments.contains_key(*n)));
        }
    }

    /// Every conversation pays for this, also those that never use the library.
    #[test]
    fn the_tools_are_cheap() {
        let size = |writes: bool| -> usize {
            Order::ALL
                .into_iter()
                .filter(|o| o.writes() == writes)
                .map(|o| serde_json::to_string(&o.tool()).unwrap().len())
                .sum()
        };
        assert!(size(false) < 4_000, "{}", size(false));
        assert!(size(true) < 6_000, "{}", size(true));
        assert!(crate::words::INSTRUCTIONS.len() < 1_800);
    }
}
