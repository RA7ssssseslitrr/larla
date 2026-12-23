//! What the item can do, as the form shows it: one line for each thing.

use library_core::{Permission, PermissionId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Needs {
    /// The author says that it needs nothing: it is not the same as not having said anything.
    pub nothing: bool,
    pub all: Vec<Need>,
}

/// What was written stays when it is turned off, in case it was a slip.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Need {
    pub id: PermissionId,
    pub on: bool,
    pub purpose: String,
    pub sites: Vec<String>,
}

impl Needs {
    pub fn of(declared: Option<&[Permission]>) -> Needs {
        let one = |id: &PermissionId| {
            let said = declared.unwrap_or_default().iter().find(|p| p.id == *id);
            Need {
                id: *id,
                on: said.is_some(),
                purpose: said.map(|p| p.purpose.clone()).unwrap_or_default(),
                sites: said.map(|p| p.sites.clone()).unwrap_or_default(),
            }
        };
        Needs {
            nothing: declared.is_some_and(<[Permission]>::is_empty),
            all: PermissionId::ALL.iter().map(one).collect(),
        }
    }

    pub fn declared(&self) -> Option<Vec<Permission>> {
        let list: Vec<Permission> = self
            .all
            .iter()
            .filter(|n| n.on)
            .map(|n| Permission {
                id: n.id,
                purpose: n.purpose.trim().to_owned(),
                sites: match n.id {
                    PermissionId::Internet => n.sites.clone(),
                    _ => Vec::new(),
                },
            })
            .collect();
        (self.nothing || !list.is_empty()).then_some(list)
    }

    pub fn set(&mut self, id: PermissionId, change: impl FnOnce(&mut Need)) {
        if let Some(need) = self.all.iter_mut().find(|n| n.id == id) {
            change(need);
        }
        if self.all.iter().any(|n| n.on) {
            self.nothing = false;
        }
    }

    pub fn set_nothing(&mut self, nothing: bool) {
        self.nothing = nothing;
        if nothing {
            self.all.iter_mut().for_each(|n| n.on = false);
        }
    }
}

#[cfg(test)]
mod tests {
    use app_shared::ItemDraft;
    use library_core::{ItemKind, Lang, Meta};

    use super::super::form::Form;
    use super::*;

    fn draft(kind: ItemKind, body: &str) -> ItemDraft {
        ItemDraft {
            lang: Lang::Es,
            meta: Meta::new(kind, "Uno"),
            body: body.into(),
        }
    }

    #[test]
    fn saying_that_it_needs_nothing_is_not_the_same_as_saying_nothing() {
        let base = draft(ItemKind::Agent, "x");
        let mut form = Form::of(&base);
        assert_eq!(form.draft(&base).meta.permissions, None);
        form.needs.set_nothing(true);
        assert_eq!(form.draft(&base).meta.permissions, Some(vec![]));
        form.needs.set(PermissionId::Internet, |n| {
            n.on = true;
            n.purpose = " Mirar el tiempo ".into();
            n.sites = vec!["example.com".into()];
        });
        assert!(!form.needs.nothing);
        let said = form.draft(&base).meta.permissions.unwrap();
        assert_eq!(said.len(), 1);
        assert_eq!(said[0].purpose, "Mirar el tiempo");
        // Turning it off keeps what was written, in case it was a slip.
        form.needs.set(PermissionId::Internet, |n| n.on = false);
        assert_eq!(form.draft(&base).meta.permissions, None);
        form.needs.set(PermissionId::Internet, |n| n.on = true);
        assert_eq!(form.draft(&base).meta.permissions, Some(said));
        // A prompt is only text: nothing is said about it.
        let prompt = draft(ItemKind::Prompt, "x");
        assert_eq!(Form::of(&prompt).draft(&prompt).meta.permissions, None);
    }
}
