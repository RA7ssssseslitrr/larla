//! Where the person is. Each place has an address after `#`, so back and forward are those of the webview (also with the
//! mouse and with Alt+←) and a screen can be opened directly while developing.

use app_shared::{ItemRef, ItemsQuery, Sort};
use leptos::prelude::*;
use library_core::{ItemKind, ItemPath, Lang, Level};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// What a list shows: the part of [`ItemsQuery`] that the person chooses.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    pub text: String,
    pub libraries: Vec<String>,
    pub kinds: Vec<ItemKind>,
    pub categories: Vec<String>,
    pub levels: Vec<Level>,
    pub tags: Vec<String>,
    pub favorites: bool,
    pub collection: Option<String>,
    pub sort: Sort,
}

impl Filter {
    pub fn library(id: &str) -> Self {
        Filter {
            libraries: vec![id.to_owned()],
            ..Self::default()
        }
    }
    pub fn kind(kind: ItemKind) -> Self {
        Filter {
            kinds: vec![kind],
            ..Self::default()
        }
    }
    pub fn category(id: &str) -> Self {
        Filter {
            categories: vec![id.to_owned()],
            ..Self::default()
        }
    }
    pub fn tag(tag: &str) -> Self {
        Filter {
            tags: vec![tag.to_owned()],
            ..Self::default()
        }
    }
    pub fn collection(id: &str) -> Self {
        Filter {
            collection: Some(id.to_owned()),
            ..Self::default()
        }
    }
    pub fn favorites() -> Self {
        Filter {
            favorites: true,
            ..Self::default()
        }
    }
    pub fn search(text: &str) -> Self {
        Filter {
            text: text.to_owned(),
            ..Self::default()
        }
    }

    /// The order that brings the list. `lang` is the language of the person.
    pub fn query(&self, lang: Lang, only_lang: bool) -> ItemsQuery {
        ItemsQuery {
            text: self.text.trim().to_owned(),
            libraries: self.libraries.clone(),
            kinds: self.kinds.clone(),
            categories: self.categories.clone(),
            levels: self.levels.clone(),
            tags: self.tags.clone(),
            country: None,
            lang: Some(lang),
            only_lang,
            favorites: self.favorites,
            collection: self.collection.clone(),
            sort: self.sort,
            offset: 0,
            limit: 0,
        }
    }
}

/// Things to do with an item, shown over it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ItemSheet {
    MyVersion,
    Export,
    Install,
    Propose,
    AddToCollection,
    Delete,
}

/// A list and, beside it, the item that is open.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Browse {
    pub filter: Filter,
    pub item: Option<ItemRef>,
    pub sheet: Option<ItemSheet>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Section {
    #[default]
    Look,
    Layout,
    General,
    Shortcuts,
    Privacy,
    Backup,
    About,
}

impl Section {
    pub const ALL: &'static [Section] = &[
        Section::Look,
        Section::Layout,
        Section::General,
        Section::Shortcuts,
        Section::Privacy,
        Section::Backup,
        Section::About,
    ];
}

/// Every screen of the main window.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Route {
    #[default]
    Home,
    Browse(Browse),
    /// Write a new item: of a kind, in a library, if something was already chosen.
    NewItem {
        kind: Option<ItemKind>,
        library: Option<String>,
    },
    EditItem {
        item: ItemRef,
        lang: Option<Lang>,
        /// What there is to correct in it: it opens there.
        field: Option<String>,
    },
    Versions {
        item: ItemRef,
        lang: Option<Lang>,
    },
    Import {
        library: Option<String>,
    },
    Collections,
    Collection(String),
    /// Create a library, open one with a link, answer invitations.
    Libraries,
    /// The same place with the form of a new library already open.
    NewLibrary,
    /// The page of a library: people, sharing, synchronization.
    Library(String),
    Proposals(String),
    Proposal(String, u64),
    /// What two people changed at the same time.
    Conflicts(String),
    AiPrograms,
    Account,
    Settings(Section),
    Welcome,
    /// Every component, for those who build screens.
    Gallery,
}

impl Route {
    pub fn browse(filter: Filter) -> Route {
        Route::Browse(Browse {
            filter,
            item: None,
            sheet: None,
        })
    }

    /// An item, with everything as its list.
    pub fn item(item: ItemRef) -> Route {
        Route::Browse(Browse {
            item: Some(item),
            ..Browse::default()
        })
    }

    pub fn to_hash(&self) -> String {
        let mut q = Pairs::default();
        let path = match self {
            Route::Home => "".to_owned(),
            Route::Browse(b) => {
                let f = &b.filter;
                q.add("q", &f.text);
                f.libraries.iter().for_each(|v| q.add("library", v));
                f.kinds.iter().for_each(|v| q.add("kind", v.as_str()));
                f.categories.iter().for_each(|v| q.add("category", v));
                f.levels.iter().for_each(|v| q.add("level", v.as_str()));
                f.tags.iter().for_each(|v| q.add("tag", v));
                q.add("favorites", if f.favorites { "1" } else { "" });
                q.add("collection", f.collection.as_deref().unwrap_or_default());
                q.add(
                    "sort",
                    &if f.sort == Sort::Best {
                        String::new()
                    } else {
                        word(&f.sort)
                    },
                );
                q.add("item", &b.item.as_ref().map(item_text).unwrap_or_default());
                q.add("sheet", &b.sheet.as_ref().map(word).unwrap_or_default());
                "browse".to_owned()
            }
            Route::NewItem { kind, library } => {
                q.add("kind", kind.map(ItemKind::as_str).unwrap_or_default());
                q.add("library", library.as_deref().unwrap_or_default());
                "new".to_owned()
            }
            Route::EditItem { item, lang, field } => {
                q.add("lang", lang.map(Lang::as_str).unwrap_or_default());
                q.add("field", field.as_deref().unwrap_or_default());
                format!("edit/{}", item_text(item))
            }
            Route::Versions { item, lang } => {
                q.add("lang", lang.map(Lang::as_str).unwrap_or_default());
                format!("versions/{}", item_text(item))
            }
            Route::Import { library } => {
                q.add("library", library.as_deref().unwrap_or_default());
                "import".to_owned()
            }
            Route::Collections => "collections".to_owned(),
            Route::Collection(id) => format!("collection/{}", encode(id)),
            Route::Libraries => "libraries".to_owned(),
            Route::NewLibrary => {
                q.add("new", "1");
                "libraries".to_owned()
            }
            Route::Library(id) => format!("library/{}", encode(id)),
            Route::Proposals(id) => format!("proposals/{}", encode(id)),
            Route::Proposal(id, number) => format!("proposal/{}/{number}", encode(id)),
            Route::Conflicts(id) => format!("conflicts/{}", encode(id)),
            Route::AiPrograms => "ai".to_owned(),
            Route::Account => "account".to_owned(),
            Route::Settings(section) => format!("settings/{}", word(section)),
            Route::Welcome => "welcome".to_owned(),
            Route::Gallery => "gallery".to_owned(),
        };
        format!("#/{path}{}", q.text())
    }

    /// What cannot be understood is the home screen: an address is never a reason to fail.
    pub fn from_hash(hash: &str) -> Route {
        let hash = hash.trim_start_matches(['#', '/']);
        let (path, query) = hash.split_once('?').unwrap_or((hash, ""));
        let q = Pairs::parse(query);
        let (name, rest) = path.split_once('/').unwrap_or((path, ""));
        let lang = || q.one("lang").and_then(|l| l.parse().ok());
        let library = || q.one("library");
        let route = match name {
            "browse" => Some(Route::Browse(Browse {
                filter: Filter {
                    text: q.one("q").unwrap_or_default(),
                    libraries: q.all("library"),
                    kinds: q
                        .all("kind")
                        .iter()
                        .filter_map(|k| k.parse().ok())
                        .collect(),
                    categories: q.all("category"),
                    levels: q
                        .all("level")
                        .iter()
                        .filter_map(|l| l.parse().ok())
                        .collect(),
                    tags: q.all("tag"),
                    favorites: q.one("favorites").is_some(),
                    collection: q.one("collection"),
                    sort: q
                        .one("sort")
                        .and_then(|s| from_word(&s))
                        .unwrap_or_default(),
                },
                item: q.one("item").and_then(|i| item_from(&i)),
                sheet: q.one("sheet").and_then(|s| from_word(&s)),
            })),
            "new" => Some(Route::NewItem {
                kind: q.one("kind").and_then(|k| k.parse().ok()),
                library: library(),
            }),
            "edit" => item_from(rest).map(|item| Route::EditItem {
                item,
                lang: lang(),
                // The names of the fields are written like this, and it is looked for in the page.
                field: q
                    .one("field")
                    .filter(|f| f.chars().all(|c| c.is_ascii_lowercase() || c == '_')),
            }),
            "versions" => item_from(rest).map(|item| Route::Versions { item, lang: lang() }),
            "import" => Some(Route::Import { library: library() }),
            "collections" => Some(Route::Collections),
            "collection" => some(rest).map(Route::Collection),
            "libraries" if q.one("new").is_some() => Some(Route::NewLibrary),
            "libraries" => Some(Route::Libraries),
            "library" => some(rest).map(Route::Library),
            "proposals" => some(rest).map(Route::Proposals),
            "proposal" => rest
                .rsplit_once('/')
                .and_then(|(id, n)| Some(Route::Proposal(some(id)?, n.parse().ok()?))),
            "conflicts" => some(rest).map(Route::Conflicts),
            "ai" => Some(Route::AiPrograms),
            "account" => Some(Route::Account),
            "settings" => Some(Route::Settings(from_word(rest).unwrap_or_default())),
            "welcome" => Some(Route::Welcome),
            "gallery" => Some(Route::Gallery),
            _ => None,
        };
        route.unwrap_or_default()
    }

    /// The item that a place is about.
    fn item_mut(&mut self) -> Option<&mut ItemRef> {
        match self {
            Route::Browse(browse) => browse.item.as_mut(),
            Route::EditItem { item, .. } | Route::Versions { item, .. } => Some(item),
            _ => None,
        }
    }

    /// The collection that a place is about.
    fn collection_mut(&mut self) -> Option<&mut String> {
        match self {
            Route::Collection(id) => Some(id),
            Route::Browse(browse) => browse.filter.collection.as_mut(),
            _ => None,
        }
    }

    /// Two routes of the same screen keep it in place when going from one to the other: choosing an item does not
    /// bring the whole list again.
    pub(crate) fn screen(&self) -> Route {
        match self {
            Route::Browse(_) => Route::Browse(Browse::default()),
            Route::Settings(_) => Route::Settings(Section::default()),
            Route::NewLibrary => Route::Libraries,
            other => other.clone(),
        }
    }
}

fn some(text: &str) -> Option<String> {
    Some(decode(text)).filter(|t| !t.is_empty())
}

/// The word with which `serde` writes a value without data.
fn word<T: Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn from_word<T: DeserializeOwned>(text: &str) -> Option<T> {
    serde_json::from_value(serde_json::Value::String(text.to_owned())).ok()
}

/// `library/prompts/slug`, each part encoded.
fn item_text(item: &ItemRef) -> String {
    format!(
        "{}/{}/{}",
        encode(&item.library),
        item.path.kind.folder(),
        encode(&item.path.slug)
    )
}

fn item_from(text: &str) -> Option<ItemRef> {
    let mut parts = text.split('/');
    let (library, folder, slug) = (some(parts.next()?)?, parts.next()?, some(parts.next()?)?);
    let kind = ItemKind::from_folder(folder)?;
    parts.next().is_none().then_some(ItemRef {
        library,
        path: ItemPath { kind, slug },
    })
}

fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = |b: Option<&u8>| b.and_then(|b| (*b as char).to_digit(16));
        match (bytes[at], hex(bytes.get(at + 1)), hex(bytes.get(at + 2))) {
            (b'%', Some(high), Some(low)) => {
                out.push((high * 16 + low) as u8);
                at += 3;
            }
            (byte, _, _) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[derive(Default)]
struct Pairs(Vec<(String, String)>);

impl Pairs {
    fn add(&mut self, name: &str, value: &str) {
        if !value.is_empty() {
            self.0.push((name.to_owned(), value.to_owned()));
        }
    }
    fn text(&self) -> String {
        let all: Vec<String> = self
            .0
            .iter()
            .map(|(n, v)| format!("{n}={}", encode(v)))
            .collect();
        if all.is_empty() {
            String::new()
        } else {
            format!("?{}", all.join("&"))
        }
    }
    fn parse(text: &str) -> Pairs {
        Pairs(
            text.split('&')
                .filter_map(|p| p.split_once('='))
                .map(|(n, v)| (n.to_owned(), decode(v)))
                .collect(),
        )
    }
    fn all(&self, name: &str) -> Vec<String> {
        self.0
            .iter()
            .filter(|(n, v)| n == name && !v.is_empty())
            .map(|(_, v)| v.clone())
            .collect()
    }
    fn one(&self, name: &str) -> Option<String> {
        self.all(name).into_iter().next()
    }
}

// ── Going from one place to another ─────────────────────────────────────────────────────────────────────

/// The place of now and the history. Copy it wherever it is needed: `app().nav`.
#[derive(Clone, Copy)]
pub struct Nav {
    route: RwSignal<Route>,
    /// Position in the history of the webview, and the last one that exists.
    at: RwSignal<u32>,
    last: RwSignal<u32>,
    /// Whoever has something to ask before the person leaves (see [`Nav::hold`]).
    held: StoredValue<Option<Callback<(Leaving,)>>>,
    /// The history is going back by itself to where the person still is.
    returning: StoredValue<bool>,
    /// The items and collections that got another name, and the last step that can still have the old one.
    renamed: StoredValue<Vec<Renamed>>,
}

#[derive(Clone, Debug, PartialEq)]
struct Renamed {
    until: u32,
    name: NewName,
}

/// From one to the other.
#[derive(Clone, Debug, PartialEq)]
enum NewName {
    Item(ItemRef, ItemRef),
    Collection(String, String),
}

/// The same place, with everything called as it is called now. `at`: its step in the history.
fn with_new_names(mut route: Route, at: u32, renamed: &[Renamed]) -> Route {
    for renamed in renamed.iter().filter(|n| at <= n.until) {
        match &renamed.name {
            NewName::Item(from, to) => {
                if let Some(item) = route.item_mut().filter(|item| *item == from) {
                    item.clone_from(to);
                }
            }
            NewName::Collection(from, to) => {
                if let Some(id) = route.collection_mut().filter(|id| *id == from) {
                    id.clone_from(to);
                }
            }
        }
    }
    route
}

/// Where the person was going when a screen asked them to wait.
#[derive(Clone, Debug, PartialEq)]
pub enum Leaving {
    To(Route),
    /// To a place that takes the step of this one: another language of the same item.
    Instead(Route),
    /// Back or forward, so many steps.
    Steps(i32),
}

fn address() -> Route {
    Route::from_hash(&window().location().hash().unwrap_or_default())
}

impl Nav {
    pub(crate) fn new() -> Nav {
        Nav {
            route: RwSignal::new(Route::Home),
            at: RwSignal::new(0),
            last: RwSignal::new(0),
            held: StoredValue::new(None),
            returning: StoredValue::new(false),
            renamed: StoredValue::new(Vec::new()),
        }
    }

    /// An item has another name since now. The steps behind still have the old one.
    pub fn item_renamed(self, from: &ItemRef, to: &ItemRef) {
        self.is_called(NewName::Item(from.clone(), to.clone()));
    }

    /// The same for a collection. If it is the place of now, the person stays in it.
    pub fn collection_renamed(self, from: &str, to: &str) {
        self.is_called(NewName::Collection(from.to_owned(), to.to_owned()));
        let route = self.route.get_untracked();
        let now = self.called_now(route.clone());
        if now != route {
            self.replace(now);
        }
    }

    fn is_called(self, name: NewName) {
        let until = self.at.get_untracked();
        self.renamed
            .update_value(|all| all.push(Renamed { until, name }));
    }

    /// What a collection that somebody knew as `id` is called now.
    pub fn collection_now(self, id: &str) -> String {
        match self.called_now_from(Route::Collection(id.to_owned()), 0) {
            Route::Collection(id) => id,
            _ => id.to_owned(),
        }
    }

    fn called_now(self, route: Route) -> Route {
        self.called_now_from(route, self.at.get_untracked())
    }

    fn called_now_from(self, route: Route, at: u32) -> Route {
        self.renamed
            .with_value(|all| with_new_names(route, at, all))
    }

    /// Going back to a step that has the old name of an item takes the person to the item.
    pub(crate) fn follow_names(self) {
        Effect::new(move |_| {
            let route = self.route.get();
            let now = self.called_now(route.clone());
            if now != route {
                self.replace(now);
            }
        });
    }

    /// Reads the address of now and follows the history of the webview.
    pub(crate) fn start(self) {
        self.route.set(address());
        self.write(true);
        let follow = window_event_listener(leptos::ev::popstate, move |event| {
            let Some(at) = event.state().as_f64() else {
                return self.written_outside();
            };
            let at = at as u32;
            if self.returning.get_value() {
                return self.returning.set_value(false);
            }
            let steps = at as i32 - self.at.get_untracked() as i32;
            if steps != 0
                && let Some(ask) = self.held.get_value()
                && let Ok(history) = leptos::prelude::window().history()
            {
                // The webview has already moved: it goes back to the place that is still on the screen.
                self.returning.set_value(true);
                let _ = history.go_with_delta(-steps);
                return ask.run((Leaving::Steps(steps),));
            }
            self.at.set(at);
            self.last.update(|last| *last = (*last).max(at));
            self.route.set(address());
        });
        // The window lives as long as the program: the listener is never removed.
        std::mem::forget(follow);
    }

    /// The small window opens an item here by writing the address of this one. The webview has already added a step of
    /// its own, without the number of ours.
    fn written_outside(self) {
        let to = address();
        let same = self.route.with_untracked(|now| *now == to);
        let ask = self.held.get_value();
        if (same || ask.is_some())
            && let Ok(history) = window().history()
        {
            self.returning.set_value(true);
            let _ = history.back();
            self.last.set(self.at.get_untracked());
            if let Some(ask) = ask.filter(|_| !same) {
                ask.run((Leaving::To(to),));
            }
            return;
        }
        self.at.update(|at| *at += 1);
        self.last.set(self.at.get_untracked());
        self.route.set(to);
        self.write(true);
    }

    fn write(self, replace: bool) {
        let hash = self.route.with_untracked(Route::to_hash);
        let state = f64::from(self.at.get_untracked()).into();
        if let Ok(history) = window().history() {
            let _ = if replace {
                history.replace_state_with_url(&state, "", Some(&hash))
            } else {
                history.push_state_with_url(&state, "", Some(&hash))
            };
        }
    }

    /// The place of now. Reading it inside a closure or an effect follows its changes.
    pub fn route(self) -> Route {
        self.route.get()
    }

    pub fn route_untracked(self) -> Route {
        self.route.get_untracked()
    }

    /// From now on nobody leaves this place without `ask` knowing it: it gets where the person was going and, when they
    /// say so, takes them there with [`Nav::leave`]. A screen with something unsaved uses it, and lets go when it closes.
    pub fn hold(self, ask: Callback<(Leaving,)>) {
        self.held.set_value(Some(ask));
    }

    pub fn let_go(self) {
        self.held.set_value(None);
    }

    /// Goes where the person was going, now that there is nothing left to ask.
    pub fn leave(self, to: Leaving) {
        self.let_go();
        match to {
            Leaving::To(route) => self.go(self.called_now(route)),
            Leaving::Instead(route) => self.replace(self.called_now(route)),
            Leaving::Steps(steps) => {
                if let Ok(history) = window().history() {
                    let _ = history.go_with_delta(steps);
                }
            }
        }
    }

    pub fn go(self, to: Route) {
        if self.route.with_untracked(|now| *now == to) {
            return;
        }
        if let Some(ask) = self.held.get_value() {
            return ask.run((Leaving::To(to),));
        }
        if self.route.with_untracked(|now| *now == Route::NewLibrary) {
            // Coming back is to the libraries, not to an empty form.
            self.replace(Route::Libraries);
        }
        let behind = self.at.get_untracked();
        // The steps that were ahead are gone, and the new ones know the names of now.
        self.renamed
            .update_value(|all| all.iter_mut().for_each(|n| n.until = n.until.min(behind)));
        self.at.set(behind + 1);
        self.last.set(self.at.get_untracked());
        self.route.set(to);
        self.write(false);
    }

    /// Changes the place without leaving a step to come back to: a filter while it is being written.
    pub fn replace(self, to: Route) {
        self.route.set(to);
        self.write(true);
    }

    pub fn back(self) {
        if self.at.get_untracked() > 0
            && let Ok(history) = window().history()
        {
            let _ = history.back();
        }
    }

    /// Back, or to a place when there is nothing behind: for «Cancel» and «Close».
    pub fn back_or(self, to: Route) {
        let to = self.behind(to);
        match self.held.get_value() {
            Some(ask) => ask.run((to,)),
            None => self.leave(to),
        }
    }

    /// Where [`Nav::back_or`] goes.
    pub fn behind(self, to: Route) -> Leaving {
        if self.at.get_untracked() > 0 {
            Leaving::Steps(-1)
        } else {
            Leaving::Instead(to)
        }
    }

    pub fn forward(self) {
        if let Ok(history) = window().history() {
            let _ = history.forward();
        }
    }

    pub fn can_go_back(self) -> bool {
        self.at.get() > 0
    }

    pub fn can_go_forward(self) -> bool {
        self.at.get() < self.last.get()
    }

    /// Changes the list that is open, or opens one.
    pub fn filter(self, change: impl FnOnce(&mut Filter)) {
        let mut browse = match self.route_untracked() {
            Route::Browse(browse) => browse,
            _ => Browse::default(),
        };
        change(&mut browse.filter);
        browse.sheet = None;
        self.go(Route::Browse(browse));
    }

    /// Opens an item beside the list that is open.
    pub fn open(self, item: ItemRef) {
        let filter = match self.route_untracked() {
            Route::Browse(browse) => browse.filter,
            _ => Filter::default(),
        };
        self.go(Route::Browse(Browse {
            filter,
            item: Some(item),
            sheet: None,
        }));
    }

    pub fn close_item(self) {
        if let Route::Browse(browse) = self.route_untracked() {
            self.go(Route::browse(browse.filter));
        }
    }

    /// Opens or closes a sheet over the item.
    pub fn sheet(self, sheet: Option<ItemSheet>) {
        if let Route::Browse(browse) = self.route_untracked() {
            self.go(Route::Browse(Browse { sheet, ..browse }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(slug: &str) -> ItemRef {
        ItemRef {
            library: "mi biblioteca/ñ&=?".into(),
            path: ItemPath {
                kind: ItemKind::Prompt,
                slug: slug.into(),
            },
        }
    }

    #[test]
    fn every_place_has_an_address_that_brings_back_to_it() {
        let filter = Filter {
            text: "acta & reunión 日本 100%".into(),
            libraries: vec!["a".into(), "b/c".into()],
            kinds: vec![ItemKind::Prompt, ItemKind::Skill],
            categories: vec!["daily-life".into()],
            levels: vec![Level::Beginner],
            tags: vec!["uno dos".into()],
            favorites: true,
            collection: Some("lib/col".into()),
            sort: Sort::MostUsed,
        };
        let id = || "lib/ñ".to_string();
        let mut all = vec![
            Route::Home,
            Route::browse(Filter::default()),
            Route::Browse(Browse {
                filter,
                item: Some(item("acta")),
                sheet: Some(ItemSheet::MyVersion),
            }),
            Route::item(item("a")),
            Route::NewItem {
                kind: Some(ItemKind::Agent),
                library: Some(id()),
            },
            Route::NewItem {
                kind: None,
                library: None,
            },
            Route::EditItem {
                item: item("a"),
                lang: Some(Lang::PtBr),
                field: Some("author".into()),
            },
            Route::Versions {
                item: item("a"),
                lang: None,
            },
            Route::Import { library: None },
            Route::Collections,
            Route::Collection(id()),
            Route::Libraries,
            Route::NewLibrary,
            Route::Library(id()),
            Route::Proposals(id()),
            Route::Proposal(id(), 12),
            Route::Conflicts(id()),
            Route::AiPrograms,
            Route::Account,
            Route::Welcome,
            Route::Gallery,
        ];
        all.extend(Section::ALL.iter().map(|s| Route::Settings(*s)));
        for route in all {
            let hash = route.to_hash();
            assert!(hash.starts_with("#/") && hash.is_ascii(), "{hash}");
            assert_eq!(Route::from_hash(&hash), route, "{hash}");
        }
    }

    #[test]
    fn the_quick_window_opens_an_item_with_this_address() {
        // What `address_of` of crates/app-desktop/src/windows.rs writes.
        assert_eq!(
            Route::from_hash("#/browse?item=personal%2Fprompts%2Fmeeting-notes"),
            Route::item(ItemRef {
                library: "personal".into(),
                path: ItemPath {
                    kind: ItemKind::Prompt,
                    slug: "meeting-notes".into(),
                },
            })
        );
    }

    #[test]
    fn a_broken_address_is_the_home_screen() {
        for hash in [
            "",
            "#",
            "#/",
            "#/nowhere",
            "#/edit/",
            "#/edit/a/b",
            "#/edit/lib/prompts/",
            "#/edit/lib/nothing/x",
            "#/library/",
            "#/proposal/a/b",
            "#/versions/lib/prompts/x/y",
            "#/%",
            "#/collection/",
        ] {
            assert_eq!(Route::from_hash(hash), Route::Home, "{hash}");
        }
        assert_eq!(
            Route::from_hash("#/browse?kind=nope&item=x&sheet=no&sort=1&q=%FF%"),
            Route::browse(Filter::search("\u{fffd}%"))
        );
        assert!(matches!(
            Route::from_hash("#/edit/lib/prompts/a?field=%22%5D"),
            Route::EditItem { field: None, .. }
        ));
        assert_eq!(
            Route::from_hash("#/settings/nope"),
            Route::Settings(Section::Look)
        );
    }

    #[test]
    fn a_step_with_the_old_name_of_an_item_leads_to_the_item() {
        let name = |until, from: &str, to: &str| Renamed {
            until,
            name: NewName::Item(item(from), item(to)),
        };
        let all = [name(3, "a", "b"), name(5, "b", "c")];
        let edit = |slug: &str| Route::EditItem {
            item: item(slug),
            lang: None,
            field: None,
        };
        assert_eq!(with_new_names(edit("a"), 2, &all), edit("c"));
        assert_eq!(
            with_new_names(Route::item(item("b")), 5, &all),
            Route::item(item("c"))
        );
        // Another item can have taken the name since then.
        assert_eq!(with_new_names(edit("a"), 4, &all), edit("a"));
        assert_eq!(with_new_names(Route::Home, 0, &all), Route::Home);
    }

    #[test]
    fn a_step_with_the_old_name_of_a_collection_leads_to_it() {
        let all = [Renamed {
            until: 3,
            name: NewName::Collection("personal/a".into(), "personal/b".into()),
        }];
        let route = |id: &str| Route::Collection(id.into());
        let list = |id: &str| Route::browse(Filter::collection(id));
        assert_eq!(
            with_new_names(route("personal/a"), 3, &all),
            route("personal/b")
        );
        assert_eq!(
            with_new_names(list("personal/a"), 0, &all),
            list("personal/b")
        );
        assert_eq!(
            with_new_names(route("personal/a"), 4, &all),
            route("personal/a")
        );
    }

    #[test]
    fn choosing_an_item_stays_in_the_same_screen() {
        assert_eq!(
            Route::item(item("a")).screen(),
            Route::browse(Filter::favorites()).screen()
        );
        assert_eq!(Route::NewLibrary.screen(), Route::Libraries.screen());
        assert_ne!(Route::Home.screen(), Route::Collections.screen());
    }
}
