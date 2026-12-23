//! What the parts of the editor share: the fields, what is saved, what the checks say and the order that saves.

use app_shared::*;
use leptos::html;
use leptos::prelude::*;
use library_core::{ItemKind, Lang, Level};

use super::form::Form;
use super::kept::{self, Half, Kept};
use super::needs::Needs;
use super::start::blank_draft;
use crate::dom;
use crate::i18n;
use crate::nav::Leaving;
use crate::parts::ByPlace;
use crate::state::{Load, app, ask};

/// After the last key, before checking and drawing it again.
const PAUSE: u64 = 500;

macro_rules! fields {
    ($($name:ident: $type:ty),+ $(,)?) => {
        /// A signal for each field of [`Form`].
        #[derive(Clone, Copy)]
        pub struct Fields { $(pub $name: RwSignal<$type>),+ }

        impl Fields {
            fn new(form: Form) -> Fields {
                Fields { $($name: RwSignal::new(form.$name)),+ }
            }
            pub fn form(self) -> Form {
                Form { $($name: self.$name.get()),+ }
            }
            /// Only what changes: the rest stays as it is, with its cursor.
            pub fn write(self, form: Form) {
                $(if self.$name.with_untracked(|now| *now != form.$name) {
                    self.$name.set(form.$name);
                })+
            }
        }
    };
}

fields! {
    lang: Lang,
    title: String,
    description: String,
    trigger: String,
    compatibility: String,
    link: String,
    text: String,
    help: String,
    category: Option<String>,
    level: Option<Level>,
    tags: Vec<String>,
    searches: Vec<String>,
    country: Option<String>,
    author: String,
    license: Option<String>,
    origin: String,
    needs: Needs,
    follows: Option<String>,
}

/// What is saved, and with it what is being written.
#[derive(Clone, Debug, PartialEq)]
pub struct Base {
    /// `None`: it does not exist yet.
    pub item: Option<ItemRef>,
    pub draft: ItemDraft,
    /// The fingerprint of `draft`.
    pub fingerprint: Option<String>,
    /// The one that what is being written started from: another one if it was kept from another day, and none if nobody
    /// had written it in this language.
    pub expected: Option<String>,
    /// The item exists, but not in this language.
    pub adding: bool,
    /// It was created in this visit: nothing behind shows it.
    pub fresh: bool,
    /// An AI wrote it and nobody has looked at it: saving it, also without changes, is having looked.
    pub by_ai: bool,
}

impl Base {
    pub fn new(kind: ItemKind, lang: Lang) -> Base {
        Base {
            item: None,
            draft: blank_draft(kind, lang),
            fingerprint: None,
            expected: None,
            adding: false,
            fresh: false,
            by_ai: false,
        }
    }

    pub fn of(detail: &ItemDetail) -> Base {
        Base {
            item: Some(detail.card.item.clone()),
            draft: draft_of(detail),
            fingerprint: Some(detail.fingerprint.clone()),
            expected: Some(detail.fingerprint.clone()),
            adding: false,
            fresh: false,
            by_ai: detail.written_by_ai,
        }
    }

    pub fn exists(&self) -> bool {
        self.item.is_some() && !self.adding
    }

    /// The same words as another item. What others said of the original is not said of this one.
    pub fn make_new(&mut self, lang: Lang) {
        self.item = None;
        self.fingerprint = None;
        self.expected = None;
        self.adding = false;
        self.by_ai = false;
        self.fresh = true;
        self.draft.lang = lang;
        let meta = &mut self.draft.meta;
        // Alone in its item, it is a translation of nothing.
        meta.translated_from = None;
        (meta.score, meta.tested_on, meta.tested_hash) = (None, None, None);
        meta.tested_with.clear();
        (meta.reviewed, meta.reviewed_hash) = (false, None);
    }
}

/// Why what was half written of an item cannot go back to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lost {
    /// Somebody deleted it, or its library is not here any more.
    Gone,
    /// Its library, by its name, cannot be opened.
    Closed(String),
    /// Its library can no longer be changed.
    OnlyRead(String),
}

pub fn draft_of(detail: &ItemDetail) -> ItemDraft {
    ItemDraft {
        lang: detail.card.lang,
        meta: detail.meta.clone(),
        body: detail.body.clone(),
    }
}

/// Each side of the editor, when they do not fit together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pane {
    #[default]
    Write,
    Original,
    Look,
    Checks,
}

impl Pane {
    pub fn name(self) -> &'static str {
        match self {
            Pane::Write => "write",
            Pane::Original => "original",
            Pane::Look => "look",
            Pane::Checks => "checks",
        }
    }
}

/// What has to be answered before going on.
#[derive(Clone, Debug, PartialEq)]
pub enum Question {
    Leave(Leaving),
    /// Somebody else saved it: this is how it is now.
    Changed(Box<ItemDetail>, After),
    /// Somebody deleted it.
    Gone(After),
    /// The item is there, but no longer in this language.
    LangGone(After),
}

#[derive(Clone, Debug, PartialEq)]
pub enum After {
    /// Go on writing.
    Stay,
    Close,
    Go(Leaving),
}

/// What is done when it is saved.
#[derive(Clone, Debug, PartialEq)]
pub struct Then {
    pub after: After,
    /// They asked to save it again while it was being saved, and there can be something new.
    pub again: bool,
}

/// What goes with the text and is not written here.
#[derive(Clone, Default)]
pub struct Beside {
    /// A translation has it in sight.
    pub original: Option<ItemDetail>,
    /// Support files of a skill, and what there is to look at in them.
    pub files: Vec<String>,
    pub in_files: Vec<(String, Vec<Finding>)>,
    /// The languages that the item has.
    pub langs: Vec<Lang>,
}

impl Beside {
    pub fn of(detail: &ItemDetail, original: Option<ItemDetail>) -> Beside {
        Beside {
            original,
            files: detail.files.clone(),
            in_files: ByPlace::of(&detail.checks.safety).files,
            langs: detail.card.langs.clone(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Writing {
    pub kind: ItemKind,
    pub fields: Fields,
    pub base: RwSignal<Base>,
    pub beside: StoredValue<Beside>,
    /// The support file that is being read.
    pub reading: RwSignal<Option<String>>,
    /// Where something new will be saved.
    pub library: RwSignal<String>,
    /// The form of half a second ago: what is checked and drawn.
    pub settled: RwSignal<Form>,
    pub dirty: Memo<bool>,
    pub checks: RwSignal<Load<CheckReport>>,
    /// They already tried to save: from then on, an empty title is a mistake.
    pub tried: RwSignal<bool>,
    pub saving: RwSignal<bool>,
    pub then: RwSignal<Then>,
    pub failure: RwSignal<Option<(ApiError, After)>>,
    pub question: RwSignal<Option<Question>>,
    /// Since when there were changes that were not saved.
    pub restored: RwSignal<Option<i64>>,
    /// They were of an item where they can no longer be saved, so this will be another one.
    pub lost: StoredValue<Option<Lost>>,
    /// The library where it has just been saved.
    pub saved_in: RwSignal<Option<String>>,
    pub pane: RwSignal<Pane>,
    pub details: RwSignal<bool>,
    pub area: NodeRef<html::Textarea>,
    /// It was already on the screen a moment ago (`moved.rs`).
    pub came_back: bool,
    /// What is written is no longer wanted: nothing keeps it.
    pub(super) dropped: StoredValue<bool>,
    /// The place where it is kept until it is saved.
    pub(super) key: StoredValue<String>,
}

impl Writing {
    pub fn new(base: Base, library: String, beside: Beside) -> Writing {
        let kind = base.draft.meta.kind;
        let key = kept::key(base.item.as_ref(), kind, base.draft.lang);
        let before = kept::read(&key).filter(|k| k.form.differs(&base.draft, base.item.is_none()));
        let form = before
            .as_ref()
            .map_or_else(|| Form::of(&base.draft), |k| k.form.clone());
        let mut base = base;
        let mut library = library;
        if let Some(before) = &before {
            base.expected.clone_from(&before.expected);
            let offered = || {
                untrack(|| app().editable())
                    .iter()
                    .any(|l| l.id == before.library)
            };
            if base.item.is_none() && offered() {
                library.clone_from(&before.library);
            }
        } else {
            kept::forget(&key);
        }
        Writing::start(base, library, beside, form, before.map(|k| k.at))
    }

    /// Goes on with what was half written of an item where it can no longer be saved: it will be a new one. `base`: what
    /// is known of the old one.
    pub fn rescue(half: Half, lost: Lost, mut base: Base) -> Writing {
        base.make_new(half.kept.form.lang);
        let editable = untrack(|| app().editable());
        let library = (editable.iter())
            .find(|l| l.id == half.kept.library)
            .or(editable.first())
            .map_or_else(String::new, |l| l.id.clone());
        let at = Some(half.kept.at);
        let writing = Writing::start(base, library, Beside::default(), half.kept.form, at);
        // Its own place: another new one can also be half written.
        writing.key.set_value(half.key);
        writing.lost.set_value(Some(lost));
        writing
    }

    pub(super) fn start(
        base: Base,
        library: String,
        beside: Beside,
        form: Form,
        restored: Option<i64>,
    ) -> Writing {
        let kind = base.draft.meta.kind;
        let fields = Fields::new(form.clone());
        let key = kept::key(base.item.as_ref(), kind, base.draft.lang);
        let base = RwSignal::new(base);
        let settled = RwSignal::new(form);
        let dirty = Memo::new(move |_| {
            let form = fields.form();
            base.with(|b| form.differs(&b.draft, b.item.is_none()))
        });
        let checks = ask(move || {
            Some(CheckItem {
                draft: base.with(|b| settled.with(|f| f.draft(&b.draft))),
            })
        });
        let writing = Writing {
            kind,
            fields,
            base,
            beside: StoredValue::new(beside),
            reading: RwSignal::new(None),
            library: RwSignal::new(library),
            settled,
            dirty,
            checks,
            tried: RwSignal::new(false),
            saving: RwSignal::new(false),
            then: RwSignal::new(Then {
                after: After::Stay,
                again: false,
            }),
            failure: RwSignal::new(None),
            question: RwSignal::new(None),
            restored: RwSignal::new(restored),
            lost: StoredValue::new(None),
            saved_in: RwSignal::new(None),
            pane: RwSignal::new(Pane::Write),
            details: RwSignal::new(false),
            area: NodeRef::new(),
            came_back: false,
            dropped: StoredValue::new(false),
            key: StoredValue::new(key),
        };
        writing.follow();
        writing
    }

    fn follow(self) {
        let nav = app().nav;
        let turn = StoredValue::new(0u32);
        // What comes from another day is already kept, with the day when it was written: opening it is not writing.
        let already_kept = self.restored.with_untracked(Option::is_some);
        Effect::new(move |before: Option<()>| {
            let form = self.fields.form();
            self.library.track();
            self.base.track();
            // At each letter: the program can close right after the last one, and nothing tells the page.
            if before.is_some() || !already_kept {
                self.keep();
            }
            turn.update_value(|n| *n += 1);
            let mine = turn.get_value();
            dom::after(PAUSE, move || {
                if turn.try_get_value() == Some(mine)
                    && self.settled.with_untracked(|now| *now != form)
                {
                    self.settled.set(form);
                }
            });
        });
        Effect::new(move |_| {
            if self.dirty.get() {
                self.saved_in.set(None);
                nav.hold(Callback::from(move |to: Leaving| self.leave_for(to)));
            } else {
                nav.let_go();
            }
        });
        on_cleanup(move || nav.let_go());
    }

    /// Keeps what is not saved, in case the program closes.
    pub(super) fn keep(self) {
        let (Some(dirty), Some(key)) = (self.dirty.try_get_untracked(), self.key.try_get_value())
        else {
            return;
        };
        if dirty && !self.dropped.try_get_value().unwrap_or(true) {
            let kept = Kept {
                at: kept::now(),
                library: self.library.get_untracked(),
                expected: self.base.with_untracked(|b| b.expected.clone()),
                form: untrack(|| self.fields.form()),
            };
            kept::write(&key, &kept);
        } else {
            kept::forget(&key);
        }
    }

    /// Something new without anything written: there is nothing to say about it yet.
    pub fn untouched(self) -> bool {
        !self.tried.get() && !self.dirty.get() && !self.base.with(Base::exists)
    }

    // ── What the checks say ──

    /// What does not let it be saved. That something new has no title yet is not worth saying until they try.
    pub fn errors(self) -> Vec<Finding> {
        let tried = self.tried.get();
        self.checks.with(|c| {
            let errors = c.ready().map(|r| r.errors.clone()).unwrap_or_default();
            errors
                .into_iter()
                .filter(|f| tried || !matches!(f.code.as_str(), "title_empty" | "link_missing"))
                .collect()
        })
    }

    /// What is wrong with a field, to say it beside it.
    pub fn error_of(self, field: &'static str) -> Signal<Option<String>> {
        Signal::derive(move || {
            self.errors()
                .iter()
                .find(|f| f.field.as_deref() == Some(field))
                .map(i18n::finding)
        })
    }

    /// Takes the person to a field, wherever it is.
    pub fn show_field(self, field: &str) {
        self.pane.set(Pane::Write);
        let folded = [
            "category", "level", "tags", "searches", "country", "author", "license", "origin",
            "details",
        ];
        if folded.contains(&field) {
            self.details.set(true);
        }
        let field = if field == "details" {
            "category"
        } else {
            field
        }
        .to_owned();
        dom::next_frame(move || {
            if let Some(root) = dom::root() {
                let inside = "textarea, input, select, button";
                let _ = dom::focus_first(&root, &format!("[data-field=\"{field}\"] :is({inside})"));
            }
        });
    }
}
