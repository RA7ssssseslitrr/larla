//! Where an item can go and what is missing in it, without drawing anything.

use app_shared::{
    Blocked, CheckReport, Finding, ItemDetail, ItemRef, LibraryInfo, LibraryKind, Proposal,
    ProposalState, Severity, SharingCheck,
};
use library_core::Lang;

use crate::i18n::{t, tf};
use crate::screens::libraries::door::door;
use crate::screens::libraries::words::{closed, is_public, whole_organization};
use crate::screens::proposals::title_of;

/// How an item gets into a library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Somebody else reads it and decides.
    Propose,
    /// The person can write there: nobody has to be asked.
    Copy,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub library: LibraryInfo,
    pub way: Way,
}

fn way(library: &LibraryInfo, community_online: bool) -> Option<Way> {
    let remote = library.remote.as_ref()?;
    // Nobody would get it there, or there is nowhere to write it.
    if closed(library) || !door(library).is_open() {
        return None;
    }
    if library.can_edit {
        return Some(Way::Copy);
    }
    let answers = library.kind != LibraryKind::Community || community_online;
    // Only GitHub has proposals that this program knows how to send.
    (answers && remote.host == "github.com").then_some(Way::Propose)
}

/// The shared libraries where this item can go: first where its original is, then those that decide by themselves, then
/// those where the person writes.
pub fn targets(
    item: &ItemRef,
    original: Option<&ItemRef>,
    libraries: &[LibraryInfo],
    community_online: bool,
) -> Vec<Target> {
    let mut all: Vec<Target> = libraries
        .iter()
        .filter(|l| l.id != item.library)
        .filter_map(|library| {
            Some(Target {
                way: way(library, community_online)?,
                library: library.clone(),
            })
        })
        .collect();
    all.sort_by_key(|target| {
        let first = original.is_some_and(|o| o.library == target.library.id);
        (!first, target.way == Way::Copy)
    });
    all
}

/// It would go to a place where people read it who cannot see the library that it comes from.
pub fn leaves_a_team(from: Option<&LibraryInfo>, to: &LibraryInfo) -> bool {
    let Some(from) = from.filter(|l| l.kind == LibraryKind::Shared && l.remote.is_some()) else {
        return false;
    };
    let organization = whole_organization(to);
    !is_public(from)
        && (is_public(to) || organization.is_some() && organization != whole_organization(from))
}

/// Who will read what goes to a library, if it is more people than those who are in it.
pub fn many_readers(to: &LibraryInfo, everybody: &str) -> Option<String> {
    if is_public(to) {
        return Some(t(everybody));
    }
    whole_organization(to).map(|name| tf("proposals.will_organization", &[("name", &name)]))
}

/// One of the texts of the item, with what the checks said.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    pub lang: Lang,
    pub title: String,
    /// It was translated from another one, which already has the rest of the details.
    pub translated: bool,
    pub checks: CheckReport,
    /// An AI wrote it and the person has not said that it is fine.
    pub by_ai: bool,
    pub fingerprint: String,
    /// The description and when to use it.
    pub about: Vec<String>,
    pub html: String,
}

impl Checked {
    pub fn of(detail: &ItemDetail) -> Checked {
        let meta = &detail.meta;
        let about = [Some(&meta.description), meta.trigger.as_ref()];
        Checked {
            lang: detail.card.lang,
            title: meta.title.clone(),
            translated: meta.translated_from.is_some(),
            checks: detail.checks.clone(),
            by_ai: detail.written_by_ai,
            fingerprint: detail.fingerprint.clone(),
            about: about
                .into_iter()
                .flatten()
                .filter(|text| !text.trim().is_empty())
                .cloned()
                .collect(),
            html: format!("{}{}", detail.text_html, detail.help_html),
        }
    }
}

const BY_AI: &str = "written_by_ai";
const PERSONAL: &str = "personal_data";
/// What there is to know of where the item comes from. It stops nothing.
const ORIGINS: [&str; 2] = ["credit_taken_out", "original_missing"];

fn is_of(found: &Blocked, lang: Lang) -> bool {
    found.finding.code == BY_AI && found.finding.values.iter().any(|v| v == lang.as_str())
}

/// The texts that an AI wrote and the person has not read. Until the program answers, each one says it of itself.
pub fn unread(check: Option<&SharingCheck>, texts: &[Checked]) -> Vec<Lang> {
    let waits = |text: &&Checked| match check {
        Some(check) => check.to_look_at.iter().any(|b| is_of(b, text.lang)),
        None => text.by_ai,
    };
    texts.iter().filter(waits).map(|t| t.lang).collect()
}

/// The person has just said that this one is fine.
pub fn was_read(check: &mut SharingCheck, lang: Lang) {
    check.to_look_at.retain(|b| !is_of(b, lang));
}

/// The keys that stop it, each one once: allowing it lets it through in every language.
pub fn keys(check: SharingCheck) -> Vec<Blocked> {
    let mut all: Vec<Blocked> = Vec::new();
    for key in check.blocked {
        if !all.iter().any(|k| k.allow_id == key.allow_id) {
            all.push(key);
        }
    }
    all
}

/// The ones of the message are said beside it.
pub fn is_in_message(key: &Blocked) -> bool {
    key.finding.field.as_deref() == Some("message")
}

/// The data of people that others would read, in the texts and in the files that go with them.
pub fn personal(check: &SharingCheck) -> Vec<Finding> {
    let mut all: Vec<Finding> = Vec::new();
    for finding in check.to_look_at.iter().map(|b| &b.finding) {
        let is_same = |f: &Finding| (&f.values, &f.excerpt) == (&finding.values, &finding.excerpt);
        // The same mailbox in several languages is one thing to know.
        if finding.code == PERSONAL && !all.iter().any(is_same) {
            all.push(finding.clone());
        }
    }
    all
}

/// Each thing once, although every language says it with the title of its own: better the one of the text that is being
/// read, `title`.
pub fn origins(check: &SharingCheck, title: &str) -> Vec<Finding> {
    ORIGINS
        .iter()
        .filter_map(|code| {
            let mut said = check.to_look_at.iter().filter(|b| b.finding.code == *code);
            let first = said.next()?;
            let own = [first].into_iter().chain(said).find(|b| b.title == title);
            Some(own.unwrap_or(first).finding.clone())
        })
        .collect()
}

/// What a library asks for and the item does not have yet, by language. What improves an original keeps its author, so
/// nobody is asked for one.
pub fn missing(texts: &[Checked], improves: bool) -> Vec<(Lang, Finding)> {
    // Without an original, any of them counts as such.
    let any_original = texts.iter().any(|t| !t.translated);
    texts
        .iter()
        .flat_map(|text| {
            let whole = !text.translated || !any_original;
            let asked = text
                .checks
                .community
                .iter()
                .filter(move |f| whole && f.severity > Severity::Info)
                .filter(move |f| !improves || f.code != "author_missing");
            text.checks
                .errors
                .iter()
                .chain(asked)
                .map(|finding| (text.lang, finding.clone()))
        })
        .collect()
}

/// What whoever decides will be warned about. Keys are apart, because with one inside nothing is sent, and so is the data
/// of people, which is asked about ([`personal`]).
pub fn dangers(texts: &[Checked]) -> Vec<Finding> {
    let mut all: Vec<Finding> = Vec::new();
    for finding in texts.iter().flat_map(|t| &t.checks.safety) {
        // The same sentence in several languages is one thing to look at.
        let said = all
            .iter()
            .any(|f| f.code == finding.code && f.values == finding.values);
        if !["secret_key", PERSONAL].contains(&finding.code.as_str()) && !said {
            all.push(finding.clone());
        }
    }
    all
}

/// A proposal of this person, with the title of one of these texts, that nobody has answered yet.
pub fn sent_before(proposals: &[Proposal], texts: &[Checked]) -> Option<u64> {
    proposals
        .iter()
        .filter(|p| p.mine && p.state == ProposalState::InReview)
        .find(|p| {
            let (_, title) = title_of(&p.title);
            texts.iter().any(|t| t.title.trim() == title)
        })
        .map(|p| p.number)
}

#[cfg(test)]
mod tests {
    use app_shared::{ApiError, ErrorCode, RemoteInfo, Role, SyncState, Visibility};
    use library_core::{ItemKind, ItemPath};

    use super::*;

    fn library(
        id: &str,
        kind: LibraryKind,
        can_edit: bool,
        site: Option<(&str, Visibility)>,
    ) -> LibraryInfo {
        LibraryInfo {
            id: id.into(),
            name: id.into(),
            description: String::new(),
            kind,
            color: "#123456".into(),
            items: 0,
            can_edit,
            remote: site.map(|(host, visibility)| RemoteInfo {
                url: format!("https://{host}/{id}"),
                host: host.into(),
                owner: "ana".into(),
                repo: id.into(),
                visibility: Some(visibility),
                role: Some(if can_edit { Role::Write } else { Role::Read }),
                whole_organization: false,
            }),
            sync: SyncState::LocalOnly,
            trusted: true,
            unsent: 0,
            shut: false,
            apart: 0,
        }
    }

    fn item(library: &str) -> ItemRef {
        ItemRef {
            library: library.into(),
            path: ItemPath {
                kind: ItemKind::Prompt,
                slug: "a".into(),
            },
        }
    }

    #[test]
    fn it_goes_to_libraries_that_can_answer() {
        use LibraryKind::*;
        use Visibility::{Private, Public};
        let all = [
            library("mine", Personal, true, None),
            library("team", Shared, true, Some(("github.com", Private))),
            library("other", Shared, false, Some(("codeberg.org", Public))),
            library("read", Shared, false, Some(("github.com", Public))),
            library("community", Community, false, Some(("github.com", Public))),
        ];
        let ids = |from: &str, original: Option<&ItemRef>, online| -> Vec<(String, Way)> {
            targets(&item(from), original, &all, online)
                .into_iter()
                .map(|t| (t.library.id, t.way))
                .collect()
        };
        let said = |list: &[(&str, Way)]| -> Vec<(String, Way)> {
            list.iter()
                .map(|(id, way)| (id.to_string(), *way))
                .collect()
        };
        assert_eq!(
            ids("mine", None, false),
            said(&[("read", Way::Propose), ("team", Way::Copy)])
        );
        // The one that has the original goes first.
        assert_eq!(
            ids("mine", Some(&item("community")), true),
            said(&[
                ("community", Way::Propose),
                ("read", Way::Propose),
                ("team", Way::Copy)
            ])
        );
        // Not to where it already is.
        assert_eq!(ids("read", None, false), said(&[("team", Way::Copy)]));
        assert!(leaves_a_team(Some(&all[1]), &all[3]));
        assert!(!leaves_a_team(Some(&all[0]), &all[3]));
        assert!(!leaves_a_team(Some(&all[3]), &all[4]));
        let mut whole = all[1].clone();
        whole
            .remote
            .iter_mut()
            .for_each(|r| r.whole_organization = true);
        assert!(leaves_a_team(Some(&all[1]), &whole));
        assert!(leaves_a_team(Some(&whole), &all[3]));
        assert!(!leaves_a_team(Some(&whole), &whole));
    }

    #[test]
    fn it_does_not_go_to_a_library_that_does_not_open() {
        let team = |shut, code, field: &str| LibraryInfo {
            shut,
            sync: SyncState::Failed {
                error: ApiError::new(code).field(field),
            },
            ..library(
                "team",
                LibraryKind::Shared,
                true,
                Some(("github.com", Visibility::Public)),
            )
        };
        let offered = |library| targets(&item("mine"), None, &[library], false).len();
        assert_eq!(offered(team(true, ErrorCode::NoAccess, "shut")), 0);
        assert_eq!(offered(team(false, ErrorCode::NotFound, "folder")), 0);
        // What fails for a moment closes no door.
        assert_eq!(offered(team(false, ErrorCode::NoConnection, "x")), 1);
    }

    fn finding(code: &str, severity: Severity) -> Finding {
        Finding {
            code: code.into(),
            severity,
            field: None,
            excerpt: None,
            values: vec![],
            blocks_sharing: false,
            more: 0,
        }
    }

    fn check(found: &[(&str, &str)]) -> SharingCheck {
        let blocked = |(code, value): &(&str, &str)| Blocked {
            item: None,
            title: "Acta".into(),
            finding: Finding {
                values: vec![(*value).into()],
                ..finding(code, Severity::Warning)
            },
            allow_id: (*value).into(),
        };
        let (keys, rest) = found.iter().partition::<Vec<_>, _>(|f| f.0 == "secret_key");
        SharingCheck {
            blocked: keys.into_iter().map(blocked).collect(),
            to_look_at: rest.into_iter().map(blocked).collect(),
        }
    }

    #[test]
    fn the_same_thing_in_two_languages_is_said_once() {
        let mut check = check(&[
            ("secret_key", "1"),
            ("secret_key", "1"),
            ("secret_key", "2"),
            (PERSONAL, "email"),
            (PERSONAL, "email"),
            (PERSONAL, "phone"),
            ("credit_taken_out", "Minutes"),
            ("credit_taken_out", "Acta de otra persona"),
            (BY_AI, "es"),
        ]);
        assert_eq!(personal(&check).len(), 2);
        check.to_look_at[3].title = "My minutes".into();
        let said = |title: &str| origins(&check, title).remove(0).values;
        assert_eq!(said("Acta"), ["Acta de otra persona"]);
        assert_eq!(said("My minutes"), ["Minutes"]);
        assert_eq!(said("Neither"), ["Minutes"]);
        assert_eq!(origins(&check, "Acta").len(), 1);
        assert_eq!(keys(check).len(), 2);
    }

    #[test]
    fn a_translation_does_not_need_the_details_of_its_original() {
        let checks = CheckReport {
            errors: vec![finding("title_empty", Severity::Serious)],
            safety: vec![
                finding("secret_key", Severity::Serious),
                finding("personal_data", Severity::Warning),
                finding("orders_hidden_text", Severity::Warning),
            ],
            community: vec![
                finding("level_missing", Severity::Warning),
                finding("author_missing", Severity::Warning),
                finding("body_short", Severity::Info),
            ],
        };
        let text = |lang, translated| Checked {
            lang,
            title: "Acta".into(),
            translated,
            checks: checks.clone(),
            by_ai: lang == Lang::En,
            fingerprint: String::new(),
            about: vec![],
            html: String::new(),
        };
        let codes = |texts: &[Checked]| -> Vec<(Lang, String)> {
            missing(texts, true)
                .into_iter()
                .map(|(lang, f)| (lang, f.code))
                .collect()
        };
        let both = [text(Lang::Es, false), text(Lang::En, true)];
        assert_eq!(
            codes(&both),
            [
                (Lang::Es, "title_empty".to_owned()),
                (Lang::Es, "level_missing".to_owned()),
                (Lang::En, "title_empty".to_owned()),
            ]
        );
        // The original is not here: somebody has to have the details.
        assert_eq!(codes(&both[1..]).len(), 2);
        // Another one apart has to say whose it is.
        assert_eq!(missing(&both[1..], false).len(), 3);
        let codes =
            |found: Vec<Finding>| -> Vec<String> { found.into_iter().map(|f| f.code).collect() };
        assert_eq!(codes(dangers(&both)), ["orders_hidden_text"]);
        // Until the program answers, each text says it of itself.
        assert_eq!(unread(None, &both), [Lang::En]);
        let mut check = check(&[(BY_AI, "es"), (BY_AI, "ja")]);
        assert_eq!(unread(Some(&check), &both), [Lang::Es]);
        was_read(&mut check, Lang::Es);
        assert!(unread(Some(&check), &both).is_empty());
        assert_eq!(check.to_look_at.len(), 1);

        let sent = |title: &str, mine, state| Proposal {
            library: "team".into(),
            number: 7,
            title: title.into(),
            author: "ana".into(),
            state,
            at: 0,
            url: String::new(),
            mine,
            words_lost: false,
        };
        use ProposalState::*;
        let before = |p: Proposal| sent_before(&[p], &both);
        assert_eq!(before(sent("Add: Acta", true, InReview)), Some(7));
        assert_eq!(before(sent("Improve: Acta", true, InReview)), Some(7));
        assert_eq!(before(sent("Add: Acta", false, InReview)), None);
        assert_eq!(before(sent("Add: Acta", true, Declined)), None);
        assert_eq!(before(sent("Add: Acta corta", true, InReview)), None);
    }
}
