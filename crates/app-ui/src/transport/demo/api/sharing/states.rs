//! The states with which the libraries start, chosen by the address of the page.

use super::*;

/// The first one that the address says is the one that is seen.
const FAILURES: [&str; 10] = [
    "closed",
    "failed",
    "signed-out",
    "out",
    "gone",
    "slow",
    "clock",
    "newer",
    "huge",
    "busy",
];

impl Demo {
    /// What happens each time that the library of the team is synchronized.
    pub(super) fn team_failure(&self) -> Option<ApiError> {
        let one = FAILURES.iter().find(|w| word("team", w))?;
        let is_over = match *one {
            "signed-out" => (self.account.borrow().as_ref()).is_some_and(|a| !a.expired),
            "out" => self.is_answered(TO_THE_TEAM) && !word("team", "withdrawn"),
            _ => false,
        };
        trouble::failure(one).filter(|_| !is_over)
    }

    /// Whether the shared one can be asked about, or why not.
    pub fn opens(&self, library: &str) -> ApiResult<()> {
        let shut = |l: LibraryInfo| l.shut;
        match self.team_failure() {
            Some(why) if library == "team" && self.library(library).is_ok_and(shut) => Err(why),
            _ => Ok(()),
        }
    }

    /// What failed for want of a session waits again for its turn.
    pub(super) fn session_is_back(&self) {
        let ended = |l: LibraryInfo| match l.sync {
            SyncState::Failed { error } => error.code == ErrorCode::SignInAgain,
            _ => false,
        };
        if self.library("team").is_ok_and(ended) {
            let _ = self.change_library("team", |l| l.sync = SyncState::Pending { changes: 2 });
        }
    }

    /// They accept an invitation to the library that was already here.
    pub(super) fn in_the_team_again(&self) -> ApiResult<LibraryInfo> {
        self.change_library("team", |l| {
            l.sync = SyncState::UpToDate { at: Some(now()) };
            (l.shut, l.can_edit) = (false, true);
            if let Some(there) = &mut l.remote {
                there.role = Some(Role::Write);
            }
        })
    }

    /// Puts the libraries as the address of the page says.
    pub fn prepare_sharing(&self) {
        self.prepare_team();
        self.prepare_libraries();
        self.count();
    }

    fn prepare_team(&self) {
        let is = |w: &str| word("team", w);
        let mut all = self.libraries.borrow_mut();
        let Some(team) = all.iter_mut().find(|l| l.id == "team") else {
            return;
        };
        if let Some(error) = self.team_failure() {
            team.sync = SyncState::Failed { error };
            team.shut = is("out") || is("gone");
            team.unsent = if is("unsent") { 2 } else { 0 };
        } else if let Some(question) = self.first_question() {
            team.sync = SyncState::Asks { question };
        } else if is("up-to-date") {
            team.sync = SyncState::UpToDate {
                at: Some(now() - 600),
            };
        } else if is("syncing") {
            team.sync = SyncState::Syncing;
        } else if is("decide") {
            team.sync = SyncState::NeedsDecision { items: 1 };
        }
        if is("up-to-date") || is("blocked") || is("ignored") {
            self.together.nothing_to_decide();
        }
        if let Some(there) = &mut team.remote {
            if is("gone") {
                *there = remote("github.com", ME, "ventas", Visibility::Private, Role::Admin);
            }
            if is("public") {
                there.visibility = Some(Visibility::Public);
            }
            if is("elsewhere") {
                *there = remote(
                    "gitlab.com",
                    "panaderia-sol",
                    "ventas",
                    Visibility::Private,
                    Role::Write,
                );
                (there.visibility, there.role) = (None, None);
            }
            there.whole_organization = is("whole");
            if is("member") {
                there.role = Some(Role::Write);
            }
            if is("reader") {
                there.role = Some(Role::Read);
                team.can_edit = false;
                // Changes from when they could write.
                if matches!(team.sync, SyncState::Pending { .. }) && !is("unsent") {
                    team.sync = SyncState::UpToDate {
                        at: Some(now() - 600),
                    };
                }
            }
        }
        count_unsent(team);
        if is("apart") || is("apart-stays") {
            team.apart = 2;
        }
        if is("closed") {
            // Nothing of its folder can be read: neither what it is for nor how many there are.
            team.description.clear();
            (self.items.borrow_mut()).retain(|i| i.item.library != "team");
        }
        if is("repaired") {
            let what = NoticeKind::LibraryRepaired;
            self.events.happened(what, Some(&team.id), &[&team.name]);
        }
        if is("blocked") {
            self.put_key("team", "resumen-semanal");
        }
        if is("deleted") {
            self.throw_away("team");
        }
        let (mine, theirs) = if is("member") {
            (Role::Write, Role::Admin)
        } else {
            (Role::Admin, Role::Write)
        };
        let mut people = People {
            members: vec![
                member(ME, "Ana Ruiz", mine),
                member("marcos-gil", "Marcos Gil", theirs),
            ],
            invitations: vec![Invitation {
                id: 7,
                login: "misaki-t".into(),
                role: Role::Write,
                sent_at: now() - 2 * DAY,
            }],
            can_manage: !is("guest") && !is("member"),
            read_only_possible: is("organization"),
        };
        if is("organization") {
            people
                .members
                .push(member("lucia-vega", "Lucía Vega", Role::Read));
        }
        if is("crowd") {
            people.members.extend((1..=23).map(|n| {
                let name = format!("Persona de prueba con un nombre bastante largo, número {n}");
                member(
                    &format!("persona-{n}"),
                    if n % 3 == 0 { "" } else { &name },
                    Role::Write,
                )
            }));
        }
        self.sharing
            .people
            .borrow_mut()
            .insert("team".into(), people);
    }

    fn prepare_libraries(&self) {
        let is = |w: &str| word("libraries", w);
        let mut new = Vec::new();
        if is("local") {
            new.push(library(
                "recetas",
                "Recetas de casa",
                "",
                LibraryKind::Local,
                "#a8541c",
            ));
            self.copy_items("recetas");
            if is("keys") {
                self.put_key("recetas", "respuesta-a-un-cliente");
            }
            if is("data") {
                self.put_personal_data("recetas");
            }
            if is("ai-many") {
                self.write_many("recetas");
            } else if is("ai") {
                self.write_as_an_ai("recetas", 2);
            }
            if is("ai-skill") {
                let skill = by_an_ai();
                let item = ItemRef {
                    library: "recetas".into(),
                    ..skill.item
                };
                self.items.borrow_mut().push(Stored { item, ..skill });
            }
        }
        if is("broken") {
            // Of one that cannot be read, not even its colour is known.
            let mut broken = library("rota", "Notas antiguas", "", LibraryKind::Local, "");
            let why = if is("moved") {
                ErrorCode::NotFound
            } else {
                ErrorCode::DiskFailed
            };
            broken.sync = SyncState::Failed {
                error: ApiError::new(why)
                    .field("folder")
                    .detail("/home/ana/.local/share/larla/libraries/rota"),
            };
            new.push(broken);
        }
        if is("many") {
            new.extend((1..=24).map(|n| {
                let name = format!("Procedimientos internos del departamento número {n}, con un nombre largo que no cabe");
                let color = ["#2f6f5e", "#6b4fbb", "#1f7a8c", "#8a6d1f"][n % 4];
                let mut one = library(&format!("many-{n}"), &name, "", LibraryKind::Local, color);
                if n % 2 == 0 {
                    one.kind = LibraryKind::Shared;
                    one.sync = SyncState::UpToDate { at: Some(now()) };
                    one.remote = Some(remote("github.com", "panaderia-sol", &one.id, Visibility::Private, Role::Write));
                }
                one
            }));
        }
        self.libraries.borrow_mut().extend(new);
        self.prepare_first_sharing();
        let mut all = self.libraries.borrow_mut();
        if is("online")
            && let Some(community) = all.iter_mut().find(|l| l.id == "community")
        {
            community.remote = Some(remote(
                "github.com",
                "larla",
                "community",
                Visibility::Public,
                Role::Read,
            ));
            community.sync = SyncState::UpToDate {
                at: Some(now() - 3 * DAY),
            };
        }
    }

    /// The one that is only here, while it is being shared or after that was cut.
    fn prepare_first_sharing(&self) {
        let is = |w: &str| word("libraries", w);
        if is("sharing") {
            let _ = self.change_library("recetas", |l| l.sync = SyncState::Syncing);
        }
        if is("cut") || is("cut-late") || is("cut-unknown") || is("arrived") {
            let there = remote(
                "github.com",
                ME,
                "recetas-de-casa",
                Visibility::Private,
                Role::Admin,
            );
            self.cut("recetas", there, is("cut-late") || is("arrived"));
        }
        if is("arrived") {
            // Nobody has noticed yet: the form of sharing is still there.
            let _ = self.change_library("recetas", |l| l.sync = SyncState::LocalOnly);
        }
    }

    fn copy_items(&self, library: &str) {
        let mut items = self.items.borrow_mut();
        let copies: Vec<Stored> = items
            .iter()
            .filter(|s| s.item.library == "personal")
            .cloned()
            .map(|mut s| {
                s.item.library = library.into();
                (s.favorite, s.used) = (false, 0);
                s
            })
            .collect();
        items.extend(copies);
    }

    pub(super) fn put_key(&self, library: &str, slug: &str) {
        for stored in self.items.borrow_mut().iter_mut() {
            if stored.item.library == library && stored.item.path.slug == slug {
                for text in stored.texts.values_mut() {
                    text.body.push_str(&format!("\n\nClave: {}\n", key()));
                }
            }
        }
    }

    /// A telephone and a mail that are of nobody, in every text.
    fn put_personal_data(&self, library: &str) {
        let mut items = self.items.borrow_mut();
        for stored in items.iter_mut().filter(|s| s.item.library == library) {
            for text in stored.texts.values_mut() {
                text.body
                    .push_str("\n\nSi hay dudas: pedidos.prueba@gmail.com o +34 600 000 000.\n");
            }
        }
    }

    /// Everything of a library but its first item goes to what was deleted, several times over.
    pub(super) fn throw_away(&self, library: &str) {
        let mut items = self.items.borrow_mut();
        let Some(one) = items.iter().rposition(|s| s.item.library == library) else {
            return;
        };
        let gone = items.remove(one);
        let mut deleted = self.deleted.borrow_mut();
        for n in 1..8 {
            let mut copy = gone.clone();
            if n > 1 {
                copy.item.path.slug = format!("{}-{n}", copy.item.path.slug);
            }
            deleted.push((copy, now() - n * DAY));
        }
    }
}
