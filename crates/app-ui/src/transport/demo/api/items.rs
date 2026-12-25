//! The items of the demo: reading them, saving them, their versions and what is found in the lists.

use super::*;

impl Demo {
    pub fn put(&self, item: ItemRef, text: ItemText, reason: &str) -> ApiResult<ItemDetail> {
        let lang = text.lang;
        {
            let mut items = self.items.borrow_mut();
            let at = items.iter().position(|s| s.item == item);
            let stored = match at {
                Some(at) => &mut items[at],
                None => {
                    items.push(Stored {
                        item: item.clone(),
                        texts: BTreeMap::new(),
                        favorite: false,
                        used: 0,
                        updated: now(),
                        last: HashMap::new(),
                        versions: vec![],
                        looked: vec![],
                    });
                    items.last_mut().ok_or_else(missing)?
                }
            };
            let number = stored.versions.iter().filter(|v| v.lang == lang).count() as u32 + 1;
            stored.versions.push(Version {
                info: VersionInfo {
                    number,
                    id: format!("v{number}-{lang}"),
                    at: now(),
                    author: if reason == "ai" { "Claude" } else { "Ana Ruiz" }.into(),
                    fingerprint: fingerprint::of(&text),
                    reason: reason.into(),
                },
                lang,
                text: text.clone(),
            });
            stored.updated = now();
            stored.texts.insert(lang, text);
        }
        self.count();
        announce(Changed::Library {
            id: item.library.clone(),
        });
        self.detail(&self.stored(&item)?, Some(lang))
    }

    pub fn author(&self) -> Option<String> {
        let name = self.settings.borrow().author_name.trim().to_owned();
        (!name.is_empty()).then_some(name)
    }

    pub fn text_in(&self, item: &ItemRef, lang: Lang) -> ApiResult<Option<ItemText>> {
        Ok(self.stored(item)?.texts.get(&lang).cloned())
    }

    /// The item goes on with its other languages. If it has no other, it gets one.
    pub fn take_language_out(&self, item: &ItemRef, lang: Lang) -> ApiResult<()> {
        self.change_item(item, |stored| {
            if let Some(mut text) = stored.texts.remove(&lang)
                && stored.texts.is_empty()
            {
                text.lang = if lang == Lang::En { Lang::Es } else { Lang::En };
                stored.texts.insert(text.lang, text);
            }
        })
    }

    /// In a library that nobody else has, the name of an item follows its title.
    pub fn follow_title(&self, item: ItemRef, title: &str) -> ApiResult<ItemRef> {
        let library = self.library(&item.library)?;
        let slug = library_core::place::slug_from(title);
        let stays = library.kind == LibraryKind::Personal || library.remote.is_some();
        if stays || slug == item.path.slug {
            return Ok(item);
        }
        let mut now = item.clone();
        now.path.slug = self.free_slug(&item.library, item.path.kind, title);
        for stored in self.items.borrow_mut().iter_mut() {
            if stored.item == item {
                stored.item = now.clone();
            }
        }
        for collection in self.collections.borrow_mut().iter_mut() {
            for one in collection.items.iter_mut().filter(|i| **i == item) {
                *one = now.clone();
            }
        }
        Ok(now)
    }

    pub fn free_slug(&self, library: &str, kind: ItemKind, title: &str) -> String {
        let slug = library_core::place::slug_from(title);
        let items = self.items.borrow();
        let taken = |s: &str| {
            items.iter().any(|i| {
                i.item.library == library
                    && i.item.path
                        == ItemPath {
                            kind,
                            slug: s.into(),
                        }
            })
        };
        if !taken(&slug) {
            return slug;
        }
        (2..)
            .map(|n| format!("{slug}-{n}"))
            .find(|s| !taken(s))
            .unwrap_or(slug)
    }

    pub(super) fn detail(&self, stored: &Stored, lang: Option<Lang>) -> ApiResult<ItemDetail> {
        let text = pick(stored, lang).ok_or_else(missing)?;
        self.detail_of(stored, text)
    }

    pub(super) fn detail_of(&self, stored: &Stored, item: &ItemText) -> ApiResult<ItemDetail> {
        let (copied, help) = text::split_help(&item.body);
        let library = self.library(&stored.item.library)?;
        let versions = stored
            .versions
            .iter()
            .filter(|v| v.lang == item.lang)
            .count() as u32;
        let mut checks = library_core::checks::check(item);
        checks.safety.extend(texts::in_files(&stored.item, item));
        Ok(ItemDetail {
            card: card(stored, item),
            meta: item.meta.clone(),
            body: item.body.clone(),
            text: copied.to_owned(),
            text_html: markdown::to_safe_html(copied),
            help_html: markdown::to_safe_html(help),
            blanks: blanks_of(stored, copied, library.trusted),
            fingerprint: fingerprint::of(item),
            version: versions,
            versions,
            can_edit: library.can_edit,
            original: self.original_of(&item.meta),
            written_by_ai: written_by_ai(stored, item.lang),
            reviewed: is_reviewed(stored, item),
            for_ais: library_core::skill::header_for_ais(&stored.item.path.slug, item).map(|h| {
                ForAis {
                    description: h.description,
                    compatibility: h.compatibility,
                }
            }),
            checks,
            files: texts::support_files(&stored.item),
            folder: format!(
                "/home/ana/.local/share/larla/libraries/{}/{}",
                stored.item.library, stored.item.path
            ),
        })
    }

    pub fn original_of(&self, meta: &library_core::Meta) -> Option<ItemRef> {
        let from = meta.based_on.as_ref()?;
        let items = self.items.borrow();
        let found = items
            .iter()
            .find(|s| s.item.library == from.library && s.item.path.to_string() == from.path)?;
        Some(found.item.clone())
    }

    pub fn page(&self, query: &ItemsQuery) -> ItemsPage {
        let items = self.items.borrow();
        let collection = query.collection.as_ref().map(|id| {
            self.collections
                .borrow()
                .iter()
                .find(|c| c.id == *id)
                .map(|c| c.items.clone())
                .unwrap_or_default()
        });
        let docs = items.iter().enumerate().flat_map(|(at, s)| {
            s.texts.values().map(move |t| {
                let m = &t.meta;
                (
                    at,
                    t.lang,
                    Doc {
                        title: &m.title,
                        description: &m.description,
                        searches: &m.searches,
                        tags: &m.tags,
                        body: &t.body,
                    },
                )
            })
        });
        let mut only_in_body = HashSet::new();
        let order: Option<Vec<usize>> = (!query.text.trim().is_empty()).then(|| {
            let mut seen = Vec::new();
            for hit in Index::build(docs).search(&query.text) {
                if !seen.contains(&hit.id) {
                    seen.push(hit.id);
                    if hit.only_in_body {
                        only_in_body.insert(&items[hit.id].item);
                    }
                }
            }
            seen
        });

        // Every filter except one, to count what each value of that one would leave.
        let passes = |s: &Stored, t: &ItemText, skip: &str| {
            let m = &t.meta;
            let any = |name: &str, list: &[String], value: Option<&str>| {
                skip == name
                    || list.is_empty()
                    || value.is_some_and(|v| list.iter().any(|l| l == v))
            };
            let kinds: Vec<String> = query.kinds.iter().map(|k| k.to_string()).collect();
            let levels: Vec<String> = query.levels.iter().map(|l| l.to_string()).collect();
            any("libraries", &query.libraries, Some(&s.item.library))
                && any("kinds", &kinds, Some(s.item.path.kind.as_str()))
                && any("categories", &query.categories, m.category.as_deref())
                && any("levels", &levels, m.level.map(|l| l.as_str()))
                && (skip == "tags" || query.tags.iter().all(|t| m.tags.contains(t)))
                && (!query.favorites || s.favorite)
                && (!query.only_lang || query.lang.is_none_or(|l| s.texts.contains_key(&l)))
                && collection.as_ref().is_none_or(|c| c.contains(&s.item))
        };
        let candidates: Vec<(&Stored, &ItemText)> = match &order {
            Some(order) => order.iter().map(|at| &items[*at]).collect::<Vec<_>>(),
            None => items.iter().collect(),
        }
        .into_iter()
        .filter_map(|s| Some((s, pick(s, query.lang)?)))
        .collect();

        let facet = |name: &str, value: &dyn Fn(&Stored, &ItemText) -> Vec<String>| {
            let mut counts: Vec<Facet> = Vec::new();
            for (s, t) in candidates.iter().filter(|(s, t)| passes(s, t, name)) {
                for value in value(s, t) {
                    match counts.iter_mut().find(|f| f.value == value) {
                        Some(facet) => facet.count += 1,
                        None => counts.push(Facet { value, count: 1 }),
                    }
                }
            }
            counts.sort_by(|a, b| b.count.cmp(&a.count).then(a.value.cmp(&b.value)));
            counts
        };
        let facets = Facets {
            libraries: facet("libraries", &|s, _| vec![s.item.library.clone()]),
            kinds: facet("kinds", &|s, _| vec![s.item.path.kind.to_string()]),
            categories: facet("categories", &|_, t| {
                t.meta.category.clone().into_iter().collect()
            }),
            levels: facet("levels", &|_, t| {
                t.meta.level.map(|l| l.to_string()).into_iter().collect()
            }),
            tags: facet("tags", &|_, t| t.meta.tags.clone()),
        };

        let mut cards: Vec<ItemCard> = candidates
            .iter()
            .filter(|(s, t)| passes(s, t, ""))
            .map(|(s, t)| {
                let mut card = card(s, t);
                if only_in_body.contains(&s.item) {
                    card.found_in = line_with(&query.text, &t.body);
                }
                card
            })
            .collect();
        match query.sort {
            Sort::Best if order.is_some() || collection.is_some() => {}
            Sort::Best | Sort::Title => cards.sort_by_key(|c| c.title.to_lowercase()),
            Sort::Newest => cards.sort_by_key(|c| std::cmp::Reverse(c.updated_at)),
            Sort::MostUsed => cards.sort_by_key(|c| std::cmp::Reverse(c.used)),
        }
        let total = cards.len() as u32;
        let limit = if query.limit == 0 {
            60
        } else {
            query.limit.min(200)
        };
        ItemsPage {
            items: cards
                .into_iter()
                .skip(query.offset as usize)
                .take(limit as usize)
                .collect(),
            total,
            facets,
        }
    }

    pub fn save(&self, order: SaveItemOrder) -> ApiResult<ItemDetail> {
        let SaveItem {
            library,
            path,
            mut draft,
            expected,
        } = order.save;
        if !self.library(&library)?.can_edit {
            return Err(ErrorCode::ReadOnlyLibrary.into());
        }
        draft.meta.title = draft.meta.title.trim().to_owned();
        draft.body = text::tidy(&draft.body);
        if draft.meta.author.is_none() {
            draft.meta.author = self.author();
        }
        let errors = library_core::checks::check(&as_text(draft.clone())).errors;
        if let Some(error) = errors
            .into_iter()
            .find(|f| f.severity == Severity::Serious || f.field.is_some())
        {
            let mut answer = ApiError::new(ErrorCode::Invalid)
                .field(error.field.unwrap_or_else(|| "body".into()));
            answer.detail = Some(error.code);
            return Err(answer);
        }
        let new = path.is_none();
        let path = path.unwrap_or_else(|| ItemPath {
            kind: draft.meta.kind,
            slug: self.free_slug(&library, draft.meta.kind, &draft.meta.title),
        });
        let item = ItemRef { library, path };
        if new {
            return self.put(item, as_text(draft), "created");
        }
        self.meanwhile(&item, draft.lang)?;
        let now = match self.text_in(&item, draft.lang) {
            Err(_) if expected.is_some() => return Err(ErrorCode::ChangedMeanwhile.into()),
            now => now?,
        };
        if !texts::is_expected(expected.as_deref(), now.as_ref()) {
            return Err(ErrorCode::ChangedMeanwhile.into());
        }
        let item = self.follow_title(item, &draft.meta.title)?;
        let text = as_text(draft);
        // Whoever saves it has read it.
        let seen = fingerprint::of(&text);
        self.change_item(&item, |s| s.looked.push(seen))?;
        if now.as_ref() == Some(&text) {
            return self.detail(&self.stored(&item)?, Some(text.lang));
        }
        self.put(item, text, "edited")
    }

    pub fn delete(&self, order: DeleteItem) -> ApiResult<()> {
        let stored = self.stored(&order.item)?;
        self.items.borrow_mut().retain(|s| s.item != order.item);
        self.deleted.borrow_mut().push((stored, now()));
        self.count();
        announce(Changed::Library {
            id: order.item.library,
        });
        Ok(())
    }

    pub fn deleted_in(&self, order: ListDeleted) -> ApiResult<Vec<DeletedItem>> {
        let all = self.deleted.borrow();
        let of_library = all.iter().filter(|(s, _)| s.item.library == order.library);
        Ok(of_library
            .map(|(s, at)| DeletedItem {
                item: s.item.clone(),
                title: pick(s, None)
                    .map(|t| t.meta.title.clone())
                    .unwrap_or_default(),
                deleted_at: *at,
            })
            .collect())
    }

    pub fn bring_back(&self, order: RestoreDeleted) -> ApiResult<ItemDetail> {
        let found = {
            let mut all = self.deleted.borrow_mut();
            let at = all
                .iter()
                .position(|(s, _)| s.item == order.item)
                .ok_or_else(missing)?;
            all.remove(at).0
        };
        self.items.borrow_mut().push(found.clone());
        self.count();
        announce(Changed::Library {
            id: order.item.library,
        });
        self.detail(&found, None)
    }

    pub fn copy(&self, order: CopyItemOrder) -> ApiResult<ItemDetail> {
        let CopyItem {
            from,
            to_library,
            as_my_version,
            remove_original,
        } = order.copy;
        if !self.library(&to_library)?.can_edit
            || (remove_original && !self.library(&from.library)?.can_edit)
        {
            return Err(ErrorCode::ReadOnlyLibrary.into());
        }
        let stored = self.stored(&from)?;
        // One whose first sharing was cut halfway looks like one that is only here, and others may see it.
        let is_for_others =
            self.library(&to_library)?.remote.is_some() || self.is_halfway(&to_library);
        if is_for_others && !self.not_read(&stored)?.is_empty() {
            return Err(ApiError::new(ErrorCode::NotAllowed).field("by_ai"));
        }
        let mut last = None;
        let title = pick(&stored, None)
            .map(|t| t.meta.title.clone())
            .unwrap_or_default();
        let slug = self.free_slug(&to_library, from.path.kind, &title);
        for text in stored.texts.values() {
            let mut text = text.clone();
            if as_my_version {
                text.meta.based_on = Some(library_core::BasedOn {
                    title: text.meta.title.clone(),
                    author: text.meta.author.clone().unwrap_or_default(),
                    library: from.library.clone(),
                    path: from.path.to_string(),
                    fingerprint: fingerprint::of(&text),
                    license: text.meta.said_license(),
                });
                text.meta.author = self.author();
                text.meta.score = None;
                text.meta.reviewed = false;
            }
            let origin = text.meta.based_on.take();
            text.meta.based_on = origin.filter(|o| self.can_be_told(o, &to_library));
            let item = ItemRef {
                library: to_library.clone(),
                path: ItemPath {
                    kind: from.path.kind,
                    slug: slug.clone(),
                },
            };
            last = Some(self.put(item, text, "created")?);
        }
        if remove_original {
            self.delete_item(DeleteItem { item: from })?;
        }
        last.ok_or_else(missing)
    }

    pub fn versions_of(&self, order: ListVersions) -> ApiResult<Vec<VersionInfo>> {
        let stored = self.stored(&order.item)?;
        let lang = pick(&stored, order.lang).map(|t| t.lang);
        Ok(stored
            .versions
            .iter()
            .rev()
            .filter(|v| Some(v.lang) == lang)
            .map(|v| v.info.clone())
            .collect())
    }

    pub fn as_it_was(&self, order: GetVersion) -> ApiResult<ItemDetail> {
        let stored = self.stored(&order.item)?;
        let version = stored
            .versions
            .iter()
            .find(|v| v.info.id == order.version)
            .ok_or_else(missing)?;
        self.detail_of(&stored, &version.text)
    }

    pub fn compared(&self, order: Compare) -> ApiResult<Vec<DiffLine>> {
        let stored = self.stored(&order.item)?;
        let version = |id: &str| {
            stored
                .versions
                .iter()
                .find(|v| v.info.id == id)
                .map(|v| readable(&v.text))
                .ok_or_else(missing)
        };
        let after = match order.to {
            Some(id) => version(&id)?,
            None => pick(&stored, order.lang).map(readable).unwrap_or_default(),
        };
        Ok(library_core::diff::compare(&version(&order.from)?, &after))
    }

    pub fn go_back(&self, order: RestoreVersion) -> ApiResult<ItemDetail> {
        let stored = self.stored(&order.item)?;
        let version = stored
            .versions
            .iter()
            .find(|v| v.info.id == order.version)
            .ok_or_else(missing)?;
        self.put(order.item, version.text.clone(), "restored")
    }

    pub fn looked_at(&self, order: LooksGood) -> ApiResult<ItemDetail> {
        let stored = self.stored(&order.item)?;
        let of_it = |s: &Stored| {
            let mut texts = s.texts.values();
            texts
                .find(|t| fingerprint::of(t) == order.fingerprint)
                .map(|t| t.lang)
        };
        if let Some(lang) = of_it(&stored) {
            self.meanwhile(&order.item, lang)?;
        }
        let lang = of_it(&self.stored(&order.item)?).ok_or(ErrorCode::ChangedMeanwhile)?;
        self.change_item(&order.item, |s| s.looked.push(order.fingerprint))?;
        self.detail(&self.stored(&order.item)?, Some(lang))
    }
}

/// What is compared: what a person reads, not only the text.
fn readable(text: &ItemText) -> String {
    let meta = &text.meta;
    let mut said = format!("{}\n{}\n", meta.title, meta.description);
    for line in meta.trigger.iter().chain(&meta.link) {
        said.push_str(&format!("{line}\n"));
    }
    for p in meta.permissions.iter().flatten() {
        said.push_str(&format!("{}: {} {}\n", p.id, p.purpose, p.sites.join(" ")));
    }
    said + "\n" + &text.body
}

pub fn pick(stored: &Stored, lang: Option<Lang>) -> Option<&ItemText> {
    lang.and_then(|l| stored.texts.get(&l))
        .or_else(|| stored.texts.get(&Lang::En))
        .or_else(|| stored.texts.values().next())
}

/// The text of today in this language is of an AI, and the person has not said that it is fine.
pub fn written_by_ai(stored: &Stored, lang: Lang) -> bool {
    let versions = stored.versions.iter().filter(|v| v.lang == lang);
    texts::is_from_ai(versions.map(|v| &v.info))
        && (stored.texts.get(&lang))
            .is_some_and(|now| !stored.looked.contains(&fingerprint::of(now)))
}

fn is_reviewed(stored: &Stored, shown: &ItemText) -> bool {
    let mut texts = stored.texts.clone();
    texts.insert(shown.lang, shown.clone());
    let texts: Vec<ItemText> = texts.into_values().collect();
    checks::is_reviewed(&texts, &texts::read_files(&stored.item), shown.lang)
}

pub fn card(stored: &Stored, item: &ItemText) -> ItemCard {
    let m = &item.meta;
    ItemCard {
        item: stored.item.clone(),
        lang: item.lang,
        langs: stored.texts.keys().copied().collect(),
        title: for_a_list(&m.title),
        description: for_a_list(&m.description),
        category: m.category.clone(),
        tags: m.tags.clone(),
        level: m.level,
        author: m.author.as_deref().map(for_a_list),
        country: m.country.clone(),
        ai_generated: m.ai_generated,
        favorite: stored.favorite,
        used: stored.used,
        updated_at: stored.updated,
        variables: text::blanks(text::split_help(&item.body).0).len() as u32,
        preview: text::beginning(&item.body, app_shared::PREVIEW),
        has_warnings: (library_core::checks::check(item).safety.iter())
            .chain(&texts::in_files(&stored.item, item))
            .any(|f| f.severity >= Severity::Warning),
        written_by_ai: written_by_ai(stored, item.lang),
        found_in: None,
    }
}

fn blanks_of(stored: &Stored, copied: &str, trusted: bool) -> Vec<Blank> {
    text::blanks(copied)
        .into_iter()
        .map(|name| Blank {
            label: text::blank_label(&name),
            last: stored.last.get(&name).filter(|_| trusted).cloned(),
            name,
        })
        .collect()
}

pub fn as_text(draft: ItemDraft) -> ItemText {
    ItemText {
        lang: draft.lang,
        meta: draft.meta,
        body: draft.body,
    }
}

pub fn as_draft(text: ItemText) -> ItemDraft {
    ItemDraft {
        lang: text.lang,
        meta: text.meta,
        body: text.body,
    }
}
