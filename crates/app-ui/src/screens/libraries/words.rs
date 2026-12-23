//! How libraries, people and failures are said in the screens of sharing.

use app_shared::*;

use super::door::door;
pub use crate::failure::{Remedy, remedy};
use crate::i18n::{self, t, tf, tn};
use crate::icons::Icon;

/// Who can see a library, in one line. It is said the same in the list and in the page of the library.
pub fn who_sees(library: &LibraryInfo) -> String {
    match library.kind {
        LibraryKind::Personal => return t("sharing.sees_you"),
        LibraryKind::Local if cut(library).is_some() => return t("sharing.sees_maybe"),
        LibraryKind::Local => return t("sharing.sees_here"),
        LibraryKind::Community => return t("sharing.sees_community"),
        LibraryKind::Shared => {}
    }
    let Some(remote) = &library.remote else {
        return i18n::library_kind(LibraryKind::Shared);
    };
    // Until the person answers, what is written down is who could see it before.
    if let SyncState::Asks { question } = &library.sync {
        match question {
            SyncQuestion::NowPublic => return t("sharing.sees_now_public"),
            SyncQuestion::NowOrganization => return t("sharing.sees_now_organization"),
            SyncQuestion::StartedAgain { .. } | SyncQuestion::ManyGone { .. } => {}
        }
    }
    match remote.visibility {
        Some(Visibility::Public) => i18n::visibility(Visibility::Public),
        _ if remote.whole_organization => {
            tf("sharing.sees_organization", &[("name", &remote.owner)])
        }
        Some(Visibility::Private) => i18n::visibility(Visibility::Private),
        // Only GitHub says who can see something.
        None => tf("sharing.sees_site", &[("site", &remote.host)]),
    }
}

/// Who will read what is written now in a library. One that does not open any more is still shared: if it opens again,
/// what waited here is sent without asking.
pub fn who_will_read(library: &LibraryInfo) -> String {
    let who = who_sees(library);
    if door(library).is_open() {
        who
    } else {
        tf("sharing.sees_if_opens", &[("who", &who)])
    }
}

/// The organization of which everybody can see the library, also who was not invited.
pub fn whole_organization(library: &LibraryInfo) -> Option<String> {
    let remote = library.remote.as_ref()?;
    let all = remote.whole_organization && remote.visibility != Some(Visibility::Public);
    all.then(|| remote.owner.clone())
}

pub fn is_public(library: &LibraryInfo) -> bool {
    library
        .remote
        .as_ref()
        .is_some_and(|r| r.visibility == Some(Visibility::Public))
}

/// Asks whether the people of a library may read what is personal in a text. `None`: it is only here.
pub fn may_they_read(library: &LibraryInfo) -> Option<String> {
    library.remote.as_ref()?;
    Some(if is_public(library) {
        t("proposals.personal_public")
    } else if let Some(organization) = whole_organization(library) {
        tf(
            "proposals.personal_organization",
            &[("name", &organization)],
        )
    } else {
        let name = i18n::library_name(library);
        tf("proposals.personal_team", &[("library", &name)])
    })
}

/// «Only invited people · 5 items». Empty if there is nothing sure to say.
pub fn in_short(library: &LibraryInfo) -> String {
    let opens = door(library).is_open();
    if closed(library) {
        // Of a folder that cannot be read, «0 items» would be a lie.
        return if opens {
            who_sees(library)
        } else {
            String::new()
        };
    }
    let items = tn("library.items", library.items);
    if first_time(library) {
        return items; // It is no longer only here, and nobody else has it yet.
    }
    if !opens {
        return items; // Who can see it now, or whether it is still there, nobody knows.
    }
    format!("{} · {items}", who_sees(library))
}

/// It is being shared for the first time.
pub fn first_time(library: &LibraryInfo) -> bool {
    library.kind == LibraryKind::Local && library.sync == SyncState::Syncing
}

/// The copy of this computer cannot be opened: there is nothing to read, to count or to send.
pub fn closed(library: &LibraryInfo) -> bool {
    match &library.sync {
        SyncState::Failed { error } => match error.field.as_deref() {
            Some("folder") => true,
            field => library.kind == LibraryKind::Local && field != Some("left_behind"),
        },
        _ => false,
    }
}

/// Its folder is not in its place: there is nothing to send to the trash.
pub fn no_folder(library: &LibraryInfo) -> bool {
    matches!(&library.sync, SyncState::Failed { error }
        if error.code == ErrorCode::NotFound && error.field.as_deref() == Some("folder"))
}

/// Its first sharing was cut, and nobody knows whether it arrived: the address where it would be.
pub fn cut(library: &LibraryInfo) -> Option<String> {
    match &library.sync {
        SyncState::Failed { error }
            if library.kind == LibraryKind::Local
                && error.field.as_deref() == Some("left_behind") =>
        {
            Some(error.detail.clone().unwrap_or_default())
        }
        _ => None,
    }
}

/// It is not the library that this person knew, or more people see it now: nothing was done there, and updating it asks
/// about that.
pub fn asks_first(error: &ApiError) -> Option<&'static str> {
    match (error.code, error.field.as_deref()) {
        (ErrorCode::NotAllowed, Some("another_library")) => Some("sharing.people_another"),
        (ErrorCode::NotAllowed, Some("now_public")) => Some("sharing.people_public"),
        (ErrorCode::NotAllowed, Some("now_organization")) => Some("sharing.people_org"),
        _ => None,
    }
}

/// What somebody with that role can do.
pub fn role_help(role: Role) -> String {
    t(match role {
        Role::Read => "sharing.role_read_help",
        Role::Write => "sharing.role_write_help",
        Role::Admin => "sharing.role_admin_help",
    })
}

/// What an invitation lets the person do.
pub fn you_can(role: Role) -> String {
    t(match role {
        Role::Read => "sharing.you_can_read",
        Role::Write => "sharing.you_can_write",
        Role::Admin => "sharing.you_can_admin",
    })
}

/// What failed and what to do.
pub fn why(error: &ApiError) -> String {
    i18n::error(error)
}

/// What two codes mean while synchronizing: that others do not stop sending, and that the whole library is too big.
pub fn while_updating(error: ApiError) -> ApiError {
    match error.code {
        ErrorCode::ChangedMeanwhile => error.field("sync"),
        ErrorCode::TooBig => error.field("library"),
        _ => error,
    }
}

/// What a synchronization brought and sent.
pub fn moved(report: &SyncReport) -> String {
    let received = tn("sharing.received", report.received);
    let sent = tn("sharing.sent", report.sent);
    match (report.received, report.sent) {
        (0, 0) => t("sharing.nothing_moved"),
        (_, 0) => received,
        (0, _) => sent,
        _ => tf(
            "sharing.received_and_sent",
            &[("received", &received), ("sent", &sent)],
        ),
    }
}

/// The icon of a state, and whether somebody has to look at it.
pub fn state_icon(state: &SyncState) -> (Icon, bool) {
    match state {
        SyncState::LocalOnly => (Icon::Computer, false),
        SyncState::UpToDate { .. } => (Icon::Check, false),
        SyncState::Pending { .. } => (Icon::Export, false),
        SyncState::Syncing => (Icon::Sync, false),
        SyncState::NeedsDecision { .. } | SyncState::Asks { .. } => (Icon::Decide, true),
        SyncState::Failed { .. } => (Icon::Warning, true),
    }
}

/// The colours offered for a library.
pub const COLORS: [&str; 8] = [
    "#2a5fc4", "#2f6f5e", "#b5486b", "#a8541c", "#6b4fbb", "#1f7a8c", "#8a6d1f", "#5b6470",
];

pub fn color_names() -> Vec<String> {
    [
        "sharing.color_blue",
        "sharing.color_green",
        "sharing.color_pink",
        "sharing.color_brown",
        "sharing.color_violet",
        "sharing.color_teal",
        "sharing.color_mustard",
        "sharing.color_grey",
    ]
    .map(t)
    .to_vec()
}

/// The first colour that no other library has, so that nobody has to choose one to tell them apart.
pub fn free_color(libraries: &[LibraryInfo]) -> String {
    let used = |c: &str| {
        libraries
            .iter()
            .filter(|l| l.color.eq_ignore_ascii_case(c))
            .count()
    };
    COLORS
        .iter()
        .min_by_key(|c| used(c))
        .map(|c| (*c).to_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library(kind: LibraryKind, sync: SyncState, items: u32, can_edit: bool) -> LibraryInfo {
        LibraryInfo {
            id: "x".into(),
            name: "X".into(),
            description: String::new(),
            kind,
            color: String::new(),
            items,
            can_edit,
            remote: None,
            sync,
            trusted: true,
            unsent: 0,
            shut: false,
            apart: 0,
        }
    }

    #[test]
    fn a_library_whose_sharing_was_cut_is_open_and_says_where_it_may_be() {
        i18n::use_lang(library_core::Lang::Es);
        let place = "https://github.com/ana-ruiz/recetas";
        let failed = |field: &str| SyncState::Failed {
            error: ApiError::new(ErrorCode::RemoteFailed)
                .field(field)
                .detail(place),
        };
        let halfway = library(LibraryKind::Local, failed("left_behind"), 5, true);
        assert!(!closed(&halfway));
        assert_eq!(cut(&halfway).as_deref(), Some(place));
        // It would not be true that it is only here, and what it has is counted.
        assert!(!who_sees(&halfway).contains(&t("sharing.sees_here")));
        assert!(in_short(&halfway).contains('5'));
        let broken = library(LibraryKind::Local, failed("folder"), 0, true);
        assert!(closed(&broken) && cut(&broken).is_none());
        let alone = library(LibraryKind::Local, SyncState::LocalOnly, 5, true);
        assert!(!closed(&alone) && cut(&alone).is_none());
    }

    #[test]
    fn a_library_on_its_way_is_not_said_to_be_only_here() {
        i18n::use_lang(library_core::Lang::Es);
        let of = |kind, sync| library(kind, sync, 5, true);
        let leaving = of(LibraryKind::Local, SyncState::Syncing);
        assert!(first_time(&leaving));
        assert_eq!(in_short(&leaving), tn("library.items", 5));
        let alone = of(LibraryKind::Local, SyncState::LocalOnly);
        assert!(!first_time(&alone) && in_short(&alone).contains(&t("sharing.sees_here")));
        assert!(!first_time(&of(LibraryKind::Shared, SyncState::Syncing)));
    }

    #[test]
    fn nobody_is_said_to_see_a_library_that_does_not_open() {
        i18n::use_lang(library_core::Lang::Es);
        let error = ApiError::new(ErrorCode::NoAccess).field("shut");
        let mut one = library(LibraryKind::Shared, SyncState::Failed { error }, 5, true);
        assert_ne!(in_short(&one), tn("library.items", 5));
        one.shut = true;
        assert_eq!(in_short(&one), tn("library.items", 5));
        // Not even here: how many there are is not known either.
        one.sync = SyncState::Failed {
            error: ApiError::new(ErrorCode::NotFound).field("folder"),
        };
        assert_eq!(in_short(&one), "");
        one.shut = false;
        assert_eq!(in_short(&one), who_sees(&one));
    }

    /// It is sent without asking if the library opens again.
    #[test]
    fn what_is_written_in_one_that_does_not_open_is_not_said_to_stay_here() {
        i18n::use_lang(library_core::Lang::Es);
        let error = ApiError::new(ErrorCode::NoAccess).field("shut");
        let mut one = library(LibraryKind::Shared, SyncState::Failed { error }, 5, true);
        one.remote = Some(RemoteInfo {
            url: "https://github.com/panaderia-sol/ventas".into(),
            host: "github.com".into(),
            owner: "panaderia-sol".into(),
            repo: "ventas".into(),
            visibility: Some(Visibility::Private),
            role: Some(Role::Write),
            whole_organization: true,
        });
        let who = who_sees(&one);
        assert_eq!(who_will_read(&one), who);
        one.shut = true;
        let said = who_will_read(&one);
        assert!(said.contains(&who) && said != who, "{said}");
        assert!(!said.contains(&t("sharing.sees_here")), "{said}");
        // Once it is not shared any more, it is true.
        one = library(LibraryKind::Local, SyncState::LocalOnly, 5, true);
        assert_eq!(who_will_read(&one), t("sharing.sees_here"));
    }

    #[test]
    fn a_new_library_gets_a_colour_that_tells_it_apart() {
        let mut all: Vec<LibraryInfo> = Vec::new();
        for color in COLORS {
            assert_eq!(free_color(&all), color);
            let mut one = library(LibraryKind::Local, SyncState::LocalOnly, 0, true);
            one.color = color.to_uppercase();
            all.push(one);
        }
        assert_eq!(free_color(&all), COLORS[0]);
    }

    #[test]
    fn who_can_see_it_is_never_said_smaller_than_it_is() {
        i18n::use_lang(library_core::Lang::Es);
        let seen = |visibility, whole_organization, sync| {
            let mut one = library(LibraryKind::Shared, sync, 3, true);
            one.remote = Some(RemoteInfo {
                url: "https://github.com/panaderia-sol/ventas".into(),
                host: "github.com".into(),
                owner: "panaderia-sol".into(),
                repo: "ventas".into(),
                visibility,
                role: Some(Role::Write),
                whole_organization,
            });
            who_sees(&one)
        };
        let up = || SyncState::UpToDate { at: None };
        let opened = SyncState::Asks {
            question: SyncQuestion::NowPublic,
        };
        let private = Some(Visibility::Private);
        assert_eq!(seen(private, false, up()), t("sharing.private"));
        assert!(seen(private, true, up()).contains("panaderia-sol"));
        assert_eq!(seen(private, false, opened), t("sharing.sees_now_public"));
        assert_eq!(
            seen(Some(Visibility::Public), true, up()),
            t("sharing.public")
        );
        assert!(seen(None, false, up()).contains("github.com"));
    }

    #[test]
    fn what_moved_is_said_in_one_line() {
        i18n::use_lang(library_core::Lang::Es);
        let report = |received, sent| SyncReport {
            received,
            sent,
            ..SyncReport::default()
        };
        assert_eq!(moved(&report(0, 0)), t("sharing.nothing_moved"));
        let both = moved(&report(1, 2));
        assert!(both.contains('1') && both.contains('2'), "{both}");
        assert!(!moved(&report(3, 0)).contains('0'));
    }
}
