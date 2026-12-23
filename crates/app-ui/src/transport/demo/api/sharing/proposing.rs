//! Proposing an item to a library: what stops it, what is worth knowing before, and sending it.
//!
//! `?propose=credit`: its origin is in a library that not everybody sees. With `gone`, that text is not there any more.
//! With `name`, the name of one of its files looks like a key.

use library_core::safety::secrets;

use super::*;

impl Demo {
    /// The texts of an item that an AI wrote and nobody has read.
    pub(in crate::transport::demo::api) fn not_read(
        &self,
        stored: &Stored,
    ) -> ApiResult<Vec<Lang>> {
        let mut langs = Vec::new();
        for lang in stored.texts.keys() {
            if self.detail(stored, Some(*lang))?.written_by_ai {
                langs.push(*lang);
            }
        }
        Ok(langs)
    }

    pub fn before_proposing(&self, order: &ProposeItem) -> ApiResult<SharingCheck> {
        let stored = self.stored(&order.item)?;
        let title = pick(&stored, None).map(|t| t.meta.title.clone());
        let found = |finding: Finding, allow_id: String| Blocked {
            item: Some(order.item.clone()),
            title: title.clone().unwrap_or_default(),
            finding,
            allow_id,
        };
        let key = |field: &str, id: &str, covered: String| {
            let finding = Finding {
                field: Some(field.into()),
                excerpt: Some(covered),
                values: vec!["sk-".into(), id.into()],
                ..said("secret_key", Severity::Serious)
            };
            found(finding, id.into())
        };
        let mut check = self.check_sharing(CheckSharing {
            library: order.item.library.clone(),
        })?;
        for list in [&mut check.blocked, &mut check.to_look_at] {
            list.retain(|b| {
                b.item.as_ref() == Some(&order.item) && b.finding.code != "written_by_ai"
            });
        }
        for secret in secrets::find(&order.message) {
            let one = key("message", &secret.id, secret.covered);
            check.blocked.push(one);
        }
        if word("propose", "name") {
            let one = key("file_name", "name", "sk-3f9a…0697.md".into());
            check.blocked.push(one);
        }
        for lang in self.not_read(&stored)? {
            let finding = Finding {
                values: vec![lang.to_string()],
                ..said("written_by_ai", Severity::Warning)
            };
            check
                .to_look_at
                .push(found(finding, format!("read-{lang}")));
        }
        for text in stored.texts.values() {
            let code = if word("propose", "gone") {
                "original_missing"
            } else {
                "credit_taken_out"
            };
            let told = word("propose", "credit") || word("propose", "gone");
            if let Some(origin) = &text.meta.based_on
                && told
                && !order.improve_original
            {
                let finding = Finding {
                    values: vec![origin.title.clone(), origin.author.clone()],
                    ..said(code, Severity::Warning)
                };
                check.to_look_at.push(Blocked {
                    title: text.meta.title.clone(),
                    ..found(finding, String::new())
                });
            }
        }
        let stops = |b: &Blocked| b.allow_id.is_empty() || !order.allow.contains(&b.allow_id);
        check.blocked.retain(stops);
        check.to_look_at.retain(stops);
        Ok(check)
    }

    pub fn send_proposal(&self, order: ProposeItem) -> ApiResult<Proposal> {
        self.online()?;
        let me = self.me().ok_or(ErrorCode::NotSignedIn)?;
        let to = self.library(&order.to_library)?;
        self.same_place(&to.id)?;
        let stored = self.stored(&order.item)?;
        let original = stored
            .texts
            .values()
            .find_map(|t| self.original_of(&t.meta))
            .filter(|o| order.improve_original && o.library == to.id);
        if order.improve_original && original.is_none() {
            return Err(ApiError::new(ErrorCode::NotFound).field("original"));
        }
        let check = self.before_proposing(&order)?;
        if let Some(key) = check.blocked.last() {
            let mut error = ApiError::from(ErrorCode::SecretFound);
            error.field =
                (key.finding.field.clone()).filter(|f| f == "message" || f == "file_name");
            return Err(error);
        }
        if (check.to_look_at.iter()).any(|b| b.finding.code == "written_by_ai") {
            return Err(ApiError::new(ErrorCode::NotAllowed).field("by_ai"));
        }
        let there = original.map(|o| self.stored(&o)).transpose()?;
        let path = there
            .as_ref()
            .map_or(order.item.path, |s| s.item.path.clone());
        let changes = stored
            .texts
            .values()
            .map(|text| {
                let before = there.as_ref().and_then(|s| s.texts.get(&text.lang));
                (
                    path.clone(),
                    before.cloned().map(as_draft),
                    as_draft(text.clone()),
                )
            })
            .collect();
        let title = pick(&stored, Some(Lang::En)).map(|t| t.meta.title.clone());
        self.together
            .add(&title.unwrap_or_default(), &to, order.message, &me, changes)
    }
}

fn said(code: &str, severity: Severity) -> Finding {
    Finding {
        code: code.into(),
        severity,
        field: None,
        excerpt: None,
        values: vec![],
        blocks_sharing: severity == Severity::Serious,
        more: 0,
    }
}
