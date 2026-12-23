//! What the screens of sharing have to show: accounts, libraries in every state, people and invitations.
//!
//! The address of the page chooses with which one it starts, and some names that are written get always the same answer:
//! the table of `README.md` has them.

use super::*;

mod leaving;
mod proposing;
mod states;
mod trouble;

/// The one who uses the demo.
const ME: &str = "ana-ruiz";
/// An organization that does not let anybody make libraries.
const CLOSED: &str = "taller-cerrado";
/// The invitation to the library that is already here.
const TO_THE_TEAM: u64 = 32;
/// One where everybody sees what is kept there: nothing private is sent to it.
const OPEN: &str = "casa-abierta";

#[derive(Default)]
pub struct Sharing {
    /// Who is in each library. `None`: only who uses the demo.
    people: RefCell<HashMap<String, People>>,
    /// Invitations that already have an answer.
    answered: RefCell<Vec<u64>>,
    /// What the account that is being opened is for.
    wanted: Cell<Option<SignInFor>>,
    /// How many questions of the library of the team have been answered.
    answers: Cell<u32>,
    /// The first sharings that were cut, by library.
    halfway: RefCell<HashMap<String, trouble::Halfway>>,
    /// What the person let through in each library (`allow`), which is not asked again.
    allowed: RefCell<HashMap<String, Vec<String>>>,
    /// How many times somebody looked at what would leave.
    checks: Cell<u32>,
}

/// Whether the list of words of a parameter has this one: `?team=reader,crowd`.
fn word(parameter: &str, word: &str) -> bool {
    page_parameter(parameter).is_some_and(|all| all.split(',').any(|w| w == word))
}

pub fn keychain() -> bool {
    !word("account", "forgotten")
}

/// How many files cannot go in the one of the library.
pub fn stay_out() -> u32 {
    u32::from(word("team", "apart-stays"))
}

pub fn has_a_twin() -> bool {
    word("libraries", "twin")
}

/// Of somebody that the person does not know, with the name of their own one.
pub fn twin() -> LibraryInfo {
    let kind = LibraryKind::Shared;
    let mut twin = library(
        "twin",
        "Mi biblioteca",
        "Lo que uso a diario.",
        kind,
        "#2a5fc4",
    );
    if word("libraries", "restored") {
        twin.name += " (2)";
        twin.kind = LibraryKind::Local;
        twin.trusted = false;
        return twin;
    }
    twin.can_edit = false;
    twin.sync = SyncState::UpToDate { at: Some(now()) };
    twin.remote = Some(remote(
        "github.com",
        "acme",
        "biblioteca",
        Visibility::Public,
        Role::Read,
    ));
    twin
}

/// The code was given up from another place while this one waited.
pub fn cancelled() -> bool {
    word("account", "cancelled")
}

pub fn with_code() -> bool {
    !word("account", "key")
}

pub fn first_account() -> Option<Account> {
    (!word("account", "none")).then(|| Account {
        expired: word("account", "expired") || word("team", "signed-out"),
        ..account(if word("account", "community") {
            SignInFor::Community
        } else {
            SignInFor::Teams
        })
    })
}

/// What the others do not have, as the state says it. A failure hides it, and then it stays as it was.
pub fn count_unsent(library: &mut LibraryInfo) {
    library.unsent = match library.sync {
        SyncState::Pending { changes } => changes,
        SyncState::NeedsDecision { items } => items,
        SyncState::LocalOnly | SyncState::UpToDate { .. } => 0,
        _ => library.unsent,
    };
}

fn account(can: SignInFor) -> Account {
    Account {
        login: ME.into(),
        name: Some("Ana Ruiz".into()),
        can,
        remembered: keychain(),
        expired: false,
    }
}

fn member(login: &str, name: &str, role: Role) -> Member {
    Member {
        login: login.into(),
        name: (!name.is_empty()).then(|| name.into()),
        role,
        is_me: login == ME,
        is_owner: login == ME,
    }
}

fn invalid(field: &str) -> ApiError {
    ApiError::new(ErrorCode::Invalid).field(field)
}

/// A key that is of nobody, not written whole so that nobody has to wonder.
fn key() -> String {
    let middle = "q7Xr2Lm9Zt4Vb8Nc1Kd6Wf3Hs5Jg0PyQ_eRuT-iOaSd".repeat(3);
    format!("sk-ant-api03-{}AA", middle.get(..93).unwrap_or_default())
}

fn remote(host: &str, owner: &str, repo: &str, visibility: Visibility, role: Role) -> RemoteInfo {
    RemoteInfo {
        url: format!("https://{host}/{owner}/{repo}"),
        host: host.into(),
        owner: owner.into(),
        repo: repo.into(),
        visibility: Some(visibility),
        role: Some(role),
        whole_organization: false,
    }
}

/// One of each reason, many programs, and the line that says how many more there are.
fn left_out() -> Vec<SkippedFile> {
    let file = |path: String, reason: &str| SkippedFile {
        path,
        reason: reason.into(),
    };
    let mut all: Vec<SkippedFile> = SKIP_REASONS
        .iter()
        .filter(|reason| **reason != "too_many")
        .enumerate()
        .map(|(n, reason)| {
            file(
                format!("documentos/de-la-panaderia/archivo-{n}.bin"),
                reason,
            )
        })
        .collect();
    all.extend((1..=14).map(|n| file(format!("programas/instalador-{n}.exe"), "code_file")));
    all.push(file("120".into(), "too_many"));
    all
}

impl Demo {
    pub fn start_account(&self, purpose: SignInFor) {
        self.sharing.wanted.set(Some(purpose));
    }

    pub fn enter(&self, token: &str) -> ApiResult<Account> {
        let can = match token.trim() {
            "" => return Err(invalid("token")),
            // Somebody signed out, or cancelled it, while it was being looked at.
            "cancelled" => return Err(ErrorCode::BadRequest.into()),
            "wrong" => return Err(ErrorCode::SignInAgain.into()),
            "weak" => return Err(ApiError::new(ErrorCode::NoAccess).field("token")),
            _ => self.sharing.wanted.take().unwrap_or(SignInFor::Teams),
        };
        let account = account(can);
        *self.account.borrow_mut() = Some(account.clone());
        announce(Changed::Account);
        self.session_is_back();
        Ok(account)
    }

    pub fn my_organizations(&self) -> ApiResult<Vec<Organization>> {
        self.online_with_account()?;
        Ok(["panaderia-sol", OPEN, CLOSED]
            .map(|login| Organization {
                login: login.into(),
            })
            .into())
    }

    fn online_with_account(&self) -> ApiResult<()> {
        self.online()?;
        match &*self.account.borrow() {
            Some(a) if a.expired => Err(ErrorCode::SignInAgain.into()),
            Some(a) if a.can == SignInFor::Teams => Ok(()),
            _ => Err(ErrorCode::NotSignedIn.into()),
        }
    }

    /// The keys that nobody has let through.
    fn stopped(&self, library: &str, allow: &[String]) -> ApiResult<Vec<Blocked>> {
        let mut found = self.check_sharing(CheckSharing {
            library: library.into(),
        })?;
        found.blocked.retain(|b| !allow.contains(&b.allow_id));
        Ok(found.blocked)
    }

    pub fn share(&self, share: ShareLibrary) -> ApiResult<LibraryInfo> {
        self.online_with_account()?;
        if let Some(ended) = self.finish_sharing(&share.library) {
            let library = ended?;
            if library.kind == LibraryKind::Shared {
                return Ok(library);
            }
        }
        if !self.stopped(&share.library, &share.allow)?.is_empty() {
            return Err(ErrorCode::SecretFound.into());
        }
        self.let_through(&share.library, share.allow);
        if !self.unread(&share.library).is_empty() {
            return Err(ApiError::new(ErrorCode::NotAllowed).field("by_ai"));
        }
        if share.repo_name == "taken" {
            return Err(ApiError::new(ErrorCode::AlreadyExists).field("repo_name"));
        }
        if share.repo_name == "opened" {
            return Err(ApiError::new(ErrorCode::NotAllowed).field("now_public"));
        }
        if share.organization.as_deref() == Some(CLOSED) {
            return Err(ApiError::new(ErrorCode::NoAccess).field("organization"));
        }
        let of_team = share.organization.is_some();
        let owner = share.organization.unwrap_or_else(|| ME.into());
        let (repo, seen) = (share.repo_name.as_str(), share.visibility);
        if owner == OPEN && seen == Visibility::Private {
            return Err(ApiError::new(ErrorCode::NotAllowed).field("now_organization"));
        }
        let there = remote("github.com", &owner, repo, seen, Role::Admin);
        if matches!(repo, "cut" | "cut-late") {
            return Err(self.cut(&share.library, there, repo == "cut-late"));
        }
        self.now_shared(&share.library, there, of_team)
    }

    fn now_shared(&self, id: &str, there: RemoteInfo, of_team: bool) -> ApiResult<LibraryInfo> {
        let alone = People {
            members: vec![member(ME, "Ana Ruiz", Role::Admin)],
            invitations: vec![],
            can_manage: true,
            read_only_possible: of_team,
        };
        self.sharing.people.borrow_mut().insert(id.into(), alone);
        self.change_library(id, |l| {
            l.kind = LibraryKind::Shared;
            l.trusted = true;
            l.sync = SyncState::UpToDate { at: Some(now()) };
            l.remote = Some(there);
        })
    }

    pub fn join(&self, order: &JoinLibrary) -> ApiResult<LibraryInfo> {
        self.online()?;
        let url = order.url.as_str();
        let mut parts = url
            .strip_prefix("https://")
            .ok_or(ErrorCode::BadAddress)?
            .split('/')
            .filter(|p| !p.is_empty());
        let (Some(host), Some(owner), Some(repo), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(ErrorCode::BadAddress.into());
        };
        let known = |l: &LibraryInfo| l.remote.as_ref().is_some_and(|r| r.url == url);
        if self.libraries.borrow().iter().any(known) {
            return Err(ApiError::new(ErrorCode::AlreadyExists).field("url"));
        }
        let is_known = KNOWN_SITES.contains(&host);
        if !is_known && !order.site_is_known {
            return Err(ApiError::new(ErrorCode::NotAllowed).field("site"));
        }
        if let Some(error) = trouble::failure(repo) {
            return Err(error);
        }
        let invited = self.invitations_for_me().into_iter().any(|i| i.url == url);
        match repo {
            "not-a-library" => return Err(ErrorCode::BadLibrary.into()),
            "private" if host != "github.com" => return Err(ErrorCode::SignInAgain.into()),
            _ if repo == "private" || invited => {
                self.online_with_account()?;
                return Err(ErrorCode::NoAccess.into());
            }
            _ => {}
        }
        let mut letters = repo.chars();
        let name: String = letters
            .next()
            .map(|first| first.to_uppercase().chain(letters).collect())
            .unwrap_or_default();
        let mut there = remote(host, owner, repo, Visibility::Public, Role::Read);
        if host != "github.com" {
            (there.visibility, there.role) = (None, None);
        }
        self.arrived(&name.replace('-', " "), there)
    }

    fn arrived(&self, name: &str, there: RemoteInfo) -> ApiResult<LibraryInfo> {
        let mut made = library(
            &format!("library-{}", self.number()),
            name,
            "",
            LibraryKind::Shared,
            "#a8541c",
        );
        made.can_edit = there.role > Some(Role::Read);
        made.sync = SyncState::UpToDate { at: Some(now()) };
        self.sharing.people.borrow_mut().insert(
            made.id.clone(),
            People {
                members: vec![
                    Member {
                        is_owner: true,
                        ..member(&there.owner, "", Role::Admin)
                    },
                    Member {
                        is_owner: false,
                        ..member(ME, "Ana Ruiz", there.role.unwrap_or(Role::Read))
                    },
                ],
                invitations: vec![],
                can_manage: false,
                read_only_possible: false,
            },
        );
        made.remote = Some(there);
        self.libraries.borrow_mut().push(made.clone());
        announce(Changed::Libraries);
        Ok(made)
    }

    pub fn invitations_for_me(&self) -> Vec<InvitationForMe> {
        let mut all = vec![InvitationForMe {
            id: 31,
            from: "marcos-gil".into(),
            url: "https://github.com/marcos-gil/recetas".into(),
            library_name: "recetas".into(),
            role: Role::Write,
            private: true,
        }];
        if word("team", "invited") {
            all.push(InvitationForMe {
                id: TO_THE_TEAM,
                from: "marcos-gil".into(),
                url: "https://github.com/panaderia-sol/ventas".into(),
                library_name: "ventas".into(),
                role: Role::Write,
                private: true,
            });
        }
        all.retain(|i| !self.is_answered(i.id));
        all
    }

    fn is_answered(&self, invitation: u64) -> bool {
        self.sharing.answered.borrow().contains(&invitation)
    }

    pub fn answer(&self, id: u64, accept: bool) -> ApiResult<Option<LibraryInfo>> {
        self.online_with_account()?;
        let one = self.invitations_for_me().into_iter().find(|i| i.id == id);
        self.sharing.answered.borrow_mut().push(id);
        let one = one
            .filter(|_| !word("team", "withdrawn"))
            .ok_or_else(|| ApiError::new(ErrorCode::NotFound).field("invitation"))?;
        if !accept {
            return Ok(None);
        }
        if id == TO_THE_TEAM {
            return self.in_the_team_again().map(Some);
        }
        let there = remote(
            "github.com",
            &one.from,
            "recetas",
            Visibility::Private,
            one.role,
        );
        self.arrived("Recetas de la abuela", there).map(Some)
    }

    /// The answers that are not the usual one. `None`: nothing special in this library.
    pub fn sync_pretended(&self, order: &SyncLibrary) -> Option<ApiResult<SyncReport>> {
        let team = order.library == "team";
        if let Some(error) = self.team_failure().filter(|_| team) {
            return Some(Err(error));
        }
        if let Some(answer) = self.asks_first(order) {
            return Some(answer);
        }
        if self.is_halfway(&order.library) {
            let ended = self
                .online_with_account()
                .and_then(|()| self.finish_sharing(&order.library).transpose());
            return Some(ended.map(|_| SyncReport::default()));
        }
        let library = match self.library(&order.library) {
            Ok(library) => library,
            Err(error) => return Some(Err(error)),
        };
        let sent = match library.sync {
            SyncState::Pending { changes } => changes,
            _ => 0,
        };
        let blocked = match self.stopped(&order.library, &order.allow) {
            Ok(blocked) if library.can_edit && sent > 0 => blocked,
            _ => vec![],
        };
        if team && self.together.waits() || !team && sent > 0 {
            return None;
        }
        let mut report = SyncReport {
            sent: if blocked.is_empty() { sent } else { 0 },
            blocked,
            ..SyncReport::default()
        };
        if team && word("team", "ignored") {
            report.received = 3;
            report.ignored = left_out();
        }
        if report.blocked.is_empty() {
            let done = |l: &mut LibraryInfo| l.sync = SyncState::UpToDate { at: Some(now()) };
            if let Err(error) = self.change_library(&order.library, done) {
                return Some(Err(error));
            }
        }
        Some(Ok(report))
    }

    pub fn people(&self, library: &str) -> ApiResult<People> {
        self.online_with_account()?;
        self.opens(library)?;
        self.sharing
            .people
            .borrow()
            .get(library)
            .cloned()
            .ok_or_else(missing)
    }

    /// Changes the people of a library and gives them as they are afterwards.
    pub fn change_people(
        &self,
        library: &str,
        change: impl FnOnce(&mut People),
    ) -> ApiResult<People> {
        self.online_with_account()?;
        self.asks_before(library)?;
        let mut all = self.sharing.people.borrow_mut();
        let people = all.get_mut(library).ok_or_else(missing)?;
        change(people);
        Ok(people.clone())
    }

    pub fn send_invitation(&self, order: Invite) -> ApiResult<People> {
        let login = order.login.trim().trim_start_matches('@').to_owned();
        match login.as_str() {
            "" => return Err(invalid("login")),
            "nobody" => return Err(ApiError::new(ErrorCode::NotFound).field("login")),
            _ => {}
        }
        let id = u64::from(self.number()) + 100;
        self.change_people(&order.library, |people| {
            people.invitations.retain(|i| i.login != login);
            people.invitations.push(Invitation {
                id,
                login,
                role: order.role,
                sent_at: now(),
            });
        })
    }
}
