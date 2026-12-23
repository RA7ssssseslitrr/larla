//! What each tool does: checks the arguments, asks the shelf and prepares the answer. It knows nothing of the protocol.

use library_core::categories::CATEGORIES;
use library_core::checks::{self, Finding, MAX_DESCRIPTION, MAX_TAGS, MAX_TITLE, SEARCHES};
use library_core::place::{self, Place};
use library_core::{ItemKind, ItemText, Level, Meta, safety, text};
use serde::Serialize;

use crate::answers::{
    Categories, Category, Done, File, Item, Libraries, NextPart, OneLibrary, Part, Results,
};
use crate::args::{Args, needed};
use crate::tools::{
    DEFAULT_RESULTS, MAX_ADDRESS, MAX_RESULTS, MAX_SEARCH, MAX_TAG, MAX_TRIGGER, MAX_WRITTEN, Order,
};
use crate::words::{self, one_line};
use crate::{Correction, NewItem, Reading, Refusal, Search, Shelf};

const NO_ITEM: &str = "There is no item with that id in the libraries that are open to you. Look for it with search_library.";
const NO_LIBRARY: &str =
    "There is no library with that id among the ones that are open to you. See list_libraries.";
const NO_ORIGINAL: &str = "Nothing was saved: there is no item with the id of `based_on` in the libraries that are open \
                           to you.";
const NO_FILE: &str = "There is no such file, or no item with that id, in the libraries that are open to you. get_item \
                       gives the names in `files`.";
const PAST_THE_END: &str = "`offset` goes past the end: there is no more text.";

/// Of what the community library asks for, what an AI has to write from the start. The rest can wait for the person.
pub const ASKED_OF_AIS: &[&str] = &[
    "description_missing",
    "body_missing",
    "trigger_missing",
    "country_missing",
    "process_sections_missing",
    "permissions_missing",
    "permissions_not_needed",
    "purpose_missing",
    "flow_file_pasted",
];

/// The answer in JSON, or a sentence that says what is wrong.
pub type Answer = Result<String, String>;

pub fn run<S: Shelf>(shelf: &S, order: Order, args: Args, ai: &str) -> Answer {
    // Before anything else: there is nothing to fix in the arguments.
    if order.writes()
        && let Some(why) = cannot_write(shelf)
    {
        return Err(refused(&why, ""));
    }
    match order {
        Order::SearchLibrary => search(shelf, args),
        Order::GetItem => get(shelf, args),
        Order::ReadSupportFile => read_file(shelf, args),
        Order::ListCategories => categories(shelf, args),
        Order::ListLibraries => libraries(shelf, args),
        Order::CreateItem => create(shelf, args, ai),
        Order::CorrectItem => correct(shelf, args, ai),
    }
}

/// Why an AI cannot write anywhere now. `None`: it can.
pub fn cannot_write<S: Shelf>(shelf: &S) -> Option<Refusal> {
    match shelf.access() {
        Ok(access) if access.write_to.is_some() => None,
        Ok(_) => Some(Refusal::ReadOnly),
        Err(why) => Some(why),
    }
}

fn refused(refusal: &Refusal, missing: &str) -> String {
    words::refusal(refusal, missing)
}

fn json(answer: &impl Serialize) -> Answer {
    serde_json::to_string(answer).map_err(|_| "The answer could not be written.".to_owned())
}

fn no_more(args: Args, order: Order) -> Result<(), String> {
    args.end(order.arguments().into_iter().map(|(name, _)| name))
}

fn library_filter(args: &mut Args) -> Result<Option<String>, String> {
    let library = args.text("library", MAX_ADDRESS)?;
    match library.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(id) if place::is_slug(id) => Ok(Some(id.to_owned())),
        Some(_) => Err(NO_LIBRARY.to_owned()),
    }
}

fn search<S: Shelf>(shelf: &S, mut args: Args) -> Answer {
    let search = Search {
        text: args.text("text", 500)?.unwrap_or_default(),
        kinds: args.word("type", ItemKind::ALL)?.into_iter().collect(),
        category: args.text("category", 60)?.filter(|c| !c.trim().is_empty()),
        library: library_filter(&mut args)?,
        lang: args.lang()?,
        limit: args
            .number("limit", 1..=MAX_RESULTS)?
            .unwrap_or(DEFAULT_RESULTS),
        offset: args.number("offset", 0..=1_000_000)?.unwrap_or(0),
    };
    no_more(args, Order::SearchLibrary)?;
    let mut page = shelf.search(&search).map_err(|r| refused(&r, NO_LIBRARY))?;
    page.items.truncate(search.limit as usize);
    json(&Results::new(page.items, page.total, search.offset))
}

fn get<S: Shelf>(shelf: &S, mut args: Args) -> Answer {
    let id = needed("id", args.id("id", NO_ITEM)?)?;
    let lang = args.lang()?;
    let offset = args.number("offset", 0..=u32::MAX)?.unwrap_or(0) as usize;
    no_more(args, Order::GetItem)?;
    let reading = shelf.read(&id, lang).map_err(|r| refused(&r, NO_ITEM))?;
    if offset == 0 {
        let writes = shelf.access().ok().and_then(|a| a.write_to);
        let can_correct = writes.is_some() && writes.as_deref() == id.split('/').next();
        return json(&Item::new(reading, can_correct));
    }
    let (text, help) = (safety::for_ai(&reading.text), safety::for_ai(&reading.help));
    let part = Part::new(&text, &help, offset);
    if part.is_empty() {
        return Err(PAST_THE_END.to_owned());
    }
    json(&NextPart::new(&reading, part))
}

fn read_file<S: Shelf>(shelf: &S, mut args: Args) -> Answer {
    let id = needed("id", args.id("id", NO_FILE)?)?;
    let file = args.text("file", place::MAX_PATH).map_err(|_| NO_FILE)?;
    let file = needed("file", file)?;
    let offset = args.number("offset", 0..=u32::MAX)?.unwrap_or(0) as usize;
    no_more(args, Order::ReadSupportFile)?;
    let (library, path) = id.split_once('/').unwrap_or_default();
    if !matches!(
        place::understand(&format!("{path}/{file}")),
        Some(Place::Support { .. })
    ) {
        return Err(NO_FILE.to_owned());
    }
    let found = shelf
        .read_file(&id, &file)
        .map_err(|r| refused(&r, NO_FILE))?;
    let trusted = shelf
        .access()
        .is_ok_and(|a| a.libraries.iter().any(|l| l.id == library && l.trusted));
    let part = Part::new(&safety::for_ai(&found.text), "", offset);
    if part.is_empty() && offset > 0 {
        return Err(PAST_THE_END.to_owned());
    }
    json(&File::new(part, &found.warnings, trusted))
}

fn categories<S: Shelf>(shelf: &S, mut args: Args) -> Answer {
    let mut search = Search {
        library: library_filter(&mut args)?,
        kinds: args.word("type", ItemKind::ALL)?.into_iter().collect(),
        limit: 1,
        ..Search::default()
    };
    no_more(args, Order::ListCategories)?;
    let mut count = |category: Option<&str>| {
        search.category = category.map(str::to_owned);
        let page = shelf.search(&search).map_err(|r| refused(&r, NO_LIBRARY))?;
        Ok::<u32, String>(page.total)
    };
    let total = count(None)?;
    let mut categories = Vec::new();
    for id in CATEGORIES {
        categories.push(Category {
            id,
            items: count(Some(id))?,
        });
    }
    categories.retain(|c| c.items > 0);
    categories.sort_by_key(|c| std::cmp::Reverse(c.items));
    let counted: u32 = categories.iter().map(|c| c.items).sum();
    json(&Categories {
        total,
        categories,
        without_category: total.checked_sub(counted).filter(|n| *n > 0),
    })
}

fn libraries<S: Shelf>(shelf: &S, args: Args) -> Answer {
    no_more(args, Order::ListLibraries)?;
    let access = shelf.access().map_err(|r| refused(&r, NO_LIBRARY))?;
    json(&Libraries {
        user_language: access.language,
        total: access.libraries.len(),
        libraries: access
            .libraries
            .into_iter()
            .take(100)
            .map(|l| OneLibrary {
                you_can_write: access.write_to.as_ref() == Some(&l.id),
                name: one_line(&l.name, 100),
                description: one_line(&l.description, 300),
                id: l.id,
                items: l.items,
                trusted: l.trusted,
            })
            .collect(),
    })
}

fn create<S: Shelf>(shelf: &S, mut args: Args, ai: &str) -> Answer {
    let kind = needed("type", args.word("type", ItemKind::ALL)?)?;
    let item = NewItem {
        kind,
        title: needed("title", args.text("title", MAX_TITLE)?)?,
        description: needed("description", args.text("description", MAX_DESCRIPTION)?)?,
        lang: needed("lang", args.lang()?)?,
        text: needed("text", args.text("text", MAX_WRITTEN)?)?,
        category: args.word("category", CATEGORIES)?.map(str::to_owned),
        level: args.word("level", Level::ALL)?,
        tags: args.list("tags", MAX_TAGS, MAX_TAG)?.unwrap_or_default(),
        searches: args
            .list("searches", *SEARCHES.end(), MAX_SEARCH)?
            .unwrap_or_default(),
        country: args.text("country", 60)?.filter(|c| !c.is_empty()),
        link: args.text("link", MAX_ADDRESS)?.filter(|l| !l.is_empty()),
        trigger: args.text("trigger", MAX_TRIGGER)?.filter(|t| !t.is_empty()),
        // An empty list where there is nothing to declare is only an AI that fills in everything.
        permissions: args
            .permissions()?
            .filter(|p| !p.is_empty() || kind.declares_permissions()),
        based_on: args.id("based_on", NO_ORIGINAL)?,
    };
    no_more(args, Order::CreateItem)?;
    let problems = problems(&item);
    if !problems.is_empty() {
        return Err(format!(
            "Nothing was saved. Fix this and try again:\n- {}",
            problems.join("\n- ")
        ));
    }
    let saved = shelf
        .create(item, ai)
        .map_err(|r| refused(&r, NO_ORIGINAL))?;
    json(&Done::new(saved))
}

/// Everything that is wrong at once, so that the AI fixes it in one go.
fn problems(new: &NewItem) -> Vec<String> {
    let mut meta = Meta::new(new.kind, &new.title);
    meta.description = new.description.clone();
    meta.category = new.category.clone();
    meta.tags = new.tags.clone();
    meta.searches = new.searches.clone();
    meta.country = new.country.clone();
    meta.link = new.link.clone();
    meta.trigger = new.trigger.clone();
    meta.permissions = new.permissions.clone();
    let report = checks::check(&ItemText {
        lang: new.lang,
        meta,
        body: new.text.clone(),
    });
    let asked = |f: &Finding| ASKED_OF_AIS.contains(&f.code.as_str());
    let mut problems: Vec<String> = Vec::new();
    for found in report
        .errors
        .iter()
        .chain(report.community.iter().filter(|f| asked(f)))
    {
        let mut rule = words::explain(&found.code);
        // The other values repeat what was written.
        if found.code == "process_sections_missing" {
            rule = format!("{rule}: {}", found.values.join(", "));
        }
        let problem = words::problem(found.field.as_deref().unwrap_or_default(), &rule);
        if !problems.contains(&problem) {
            problems.push(problem);
        }
    }
    problems
}

fn correct<S: Shelf>(shelf: &S, mut args: Args, ai: &str) -> Answer {
    let mut change = Correction {
        id: needed("id", args.id("id", NO_ITEM)?)?,
        fingerprint: needed("fingerprint", args.text("fingerprint", 100)?)?,
        lang: args.lang()?,
        title: args.text("title", MAX_TITLE)?,
        description: args.text("description", MAX_DESCRIPTION)?,
        text: args.text("text", MAX_WRITTEN)?,
        category: args.word("category", CATEGORIES)?.map(str::to_owned),
        level: args.word("level", Level::ALL)?,
        tags: args.list("tags", MAX_TAGS, MAX_TAG)?,
        searches: args.list("searches", *SEARCHES.end(), MAX_SEARCH)?,
        country: args.text("country", 60)?,
        link: args.text("link", MAX_ADDRESS)?,
        trigger: args.text("trigger", MAX_TRIGGER)?,
        permissions: args.permissions()?,
    };
    no_more(args, Order::CorrectItem)?;
    let nothing = Correction {
        id: change.id.clone(),
        fingerprint: change.fingerprint.clone(),
        lang: change.lang,
        ..Correction::default()
    };
    if change == nothing {
        return Err("Nothing was saved: say what changes, for example `title` or `text`.".into());
    }
    let now = shelf
        .read(&change.id, change.lang)
        .map_err(|r| refused(&r, NO_ITEM))?;
    if let Some(new) = change.text.take() {
        change.text = Some(with_help(&now, new)?);
    }
    if let Some(field) = seen_in_part(&change, now) {
        let field = field.to_owned();
        return Err(refused(&Refusal::NotSeenWhole { field }, NO_ITEM));
    }
    let saved = shelf
        .correct(change, ai)
        .map_err(|r| refused(&r, NO_ITEM))?;
    json(&Done::new(saved))
}

/// `get_item` gives the help apart, so an AI easily leaves it out of the new text without wanting to lose it. If the item
/// changed after it was read, the fingerprint stops the correction later.
fn with_help(now: &Reading, new: String) -> Result<String, String> {
    if new.trim().is_empty() {
        return Err("Nothing was saved. `text`: it is empty.".into());
    }
    if !text::split_help(&new).1.is_empty() || now.help.trim().is_empty() {
        return Ok(new);
    }
    Ok(format!("{}\n\n{}", new.trim_end(), now.help.trim()))
}

/// A field that changes and that `get_item` gives only in part, because it is too long.
fn seen_in_part(change: &Correction, now: Reading) -> Option<&'static str> {
    let changes = [
        ("title", change.title.is_some()),
        ("description", change.description.is_some()),
        ("category", change.category.is_some()),
        ("country", change.country.is_some()),
        ("link", change.link.is_some()),
        ("trigger", change.trigger.is_some()),
        ("tags", change.tags.is_some()),
        ("searches", change.searches.is_some()),
        ("permissions", change.permissions.is_some()),
    ];
    let given = Item::new(now, true);
    changes
        .into_iter()
        .find(|(field, changes)| *changes && given.cut().contains(field))
        .map(|(field, _)| field)
}
