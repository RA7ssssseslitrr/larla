//! Libraries that several people have: creating them and joining them. Keeping them equal is in [`crate::syncing`], and who
//! is in them, in [`crate::people`].

use app_shared::*;
use library_core::checks::{Finding, Severity};
use library_forge::{self as forge, Address, NewRepository, RepoName};
use library_store::{self as shelf, Access, BlockedSecret, Library};

use crate::error::{forge as failed, not_written, store};
use crate::leaving::{no_keys, without_keys};
use crate::left_behind::was_refused;
use crate::libraries::random_id;
use crate::page::welcome;
use crate::state::{Halfway, Record, Remote};
use crate::{Service, lock};

pub(crate) fn role(r: forge::Role) -> Role {
    match r {
        forge::Role::Read => Role::Read,
        forge::Role::Write => Role::Write,
        forge::Role::Admin => Role::Admin,
    }
}

fn visibility(v: forge::Visibility) -> Visibility {
    match v {
        forge::Visibility::Private => Visibility::Private,
        forge::Visibility::Public => Visibility::Public,
    }
}

/// Somebody looks after this site, and many people use it.
pub(crate) fn is_known_site(host: &str) -> bool {
    KNOWN_SITES.iter().any(|s| s.eq_ignore_ascii_case(host))
}

/// Only some people could see it, and now there are more: anybody, or the whole organization.
pub(crate) fn now_seen_by_more(
    before: &Remote,
    now: Option<Visibility>,
    whole_organization: bool,
) -> Option<SyncQuestion> {
    if before.visibility != Some(Visibility::Private) {
        return None;
    }
    match now? {
        Visibility::Public => Some(SyncQuestion::NowPublic),
        Visibility::Private => (whole_organization && !before.whole_organization)
            .then_some(SyncQuestion::NowOrganization),
    }
}

/// Refuses to send something where more people would see it than this person knows.
fn not_seen_by_more(before: &Remote, there: &forge::Repository) -> ApiResult<()> {
    let now = Some(visibility(there.visibility));
    let field = match now_seen_by_more(before, now, there.internal) {
        None => return Ok(()),
        Some(SyncQuestion::NowOrganization) => "now_organization",
        Some(_) => "now_public",
    };
    Err(ApiError::new(ErrorCode::NotAllowed).field(field))
}

/// An identifier of a key that somebody marked as an example, or of a text of an AI. Anything else is ignored.
fn is_allow_id(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub(crate) fn a_key(field: Option<&str>, provider: String, covered: String, id: &str) -> Finding {
    Finding {
        code: "secret_key".into(),
        severity: Severity::Serious,
        field: field.map(str::to_owned),
        excerpt: Some(covered),
        values: vec![provider, id.to_owned()],
        blocks_sharing: true,
        more: 0,
    }
}

pub(crate) fn blocked(library: &str, found: Vec<BlockedSecret>) -> Vec<Blocked> {
    found
        .into_iter()
        .map(|b| Blocked {
            item: b.item.map(|path| ItemRef {
                library: library.to_owned(),
                path,
            }),
            title: b.title,
            // Changing the text does not take it out of the name.
            finding: a_key(
                b.in_name.then_some("file_name"),
                b.provider,
                b.covered,
                &b.id,
            ),
            allow_id: b.id,
        })
        .collect()
}

impl Service {
    pub(crate) fn organizations(&self) -> ApiResult<Vec<Organization>> {
        let list = self.github()?.organizations().map_err(failed)?;
        Ok(list
            .into_iter()
            .map(|o| Organization { login: o.login })
            .collect())
    }

    /// The record of a shared library and its repository on GitHub.
    pub(crate) fn shared(&self, id: &str) -> ApiResult<(Record, RepoName)> {
        let record = self.record(id)?;
        let repo = record
            .remote
            .as_ref()
            .ok_or(ErrorCode::BadRequest)?
            .repo()
            .ok_or(ErrorCode::Unsupported)?;
        Ok((record, repo))
    }

    /// The session, to enter a library on GitHub. Other sites only get public libraries: the session never goes there.
    pub(crate) fn password_for(&self, remote: &Remote) -> ApiResult<Option<forge::Token>> {
        if remote.host != "github.com" {
            return Ok(None);
        }
        match self.token() {
            // A public library can be read without a session, also when it has just ended.
            Err(_)
                if remote.visibility == Some(Visibility::Public)
                    && remote.role.is_none_or(|r| r == Role::Read) =>
            {
                Ok(None)
            }
            other => other,
        }
    }

    pub(crate) fn allow(&self, id: &str, allow: Vec<String>) -> ApiResult<Vec<String>> {
        let new: Vec<String> = allow.into_iter().filter(|a| is_allow_id(a)).collect();
        if !new.is_empty() {
            self.update_record(id, |r| r.allowed.extend(new))?;
        }
        self.allowed(id)
    }

    pub(crate) fn share(&self, o: ShareLibrary) -> ApiResult<LibraryInfo> {
        let _one = self.sending();
        let record = self.record(&o.library)?;
        match record.kind {
            LibraryKind::Local => {}
            // «My library» never leaves the computer: that is its promise.
            LibraryKind::Personal | LibraryKind::Community => {
                return Err(ErrorCode::NotAllowed.into());
            }
            LibraryKind::Shared => return Err(ErrorCode::AlreadyExists.into()),
        }
        self.online()?;
        let id = o.library.clone();
        lock(&self.syncing).insert(id.clone(), SyncState::Syncing);
        self.system.changed(Changed::Libraries);
        let shared = self.share_now(o, record.halfway);
        lock(&self.syncing).remove(&id);
        self.system.changed(Changed::Libraries);
        shared?;
        Ok(self.info(&self.record(&id)?))
    }

    fn share_now(&self, o: ShareLibrary, halfway: Option<Halfway>) -> ApiResult<()> {
        if let Some(halfway) = halfway {
            // The last try can have arrived: then this one is only its end.
            let ended = self.finish_sharing(&o.library);
            if ended.map_err(|_| halfway.left_behind())? {
                return Ok(());
            }
        }
        let allow = self.allow(&o.library, o.allow)?;
        let library = self.library(&o.library)?;
        // Before creating anything there.
        let nobody = Access {
            token: None,
            cancel: &self.offline,
        };
        library.can_be_sent(nobody).map_err(store)?;
        // The description and the page of the library come from its `library.yaml`.
        without_keys("repo_name", &o.repo_name, &allow)?;
        no_keys(&library.secrets(&allow).map_err(store)?)?;
        self.nothing_unseen_from_ai(&o.library, &allow)?;
        let manifest = self.snapshot(&o.library, true)?.manifest.clone();
        let github = self.github()?;
        let wanted = match o.visibility {
            Visibility::Private => forge::Visibility::Private,
            Visibility::Public => forge::Visibility::Public,
        };
        let new = NewRepository {
            name: o.repo_name.trim().to_owned(),
            description: manifest.description.clone(),
            visibility: wanted,
            organization: o.organization.clone(),
        };
        let place = match github.create_repository(&new) {
            Ok(r) => r,
            Err(forge::ForgeError::AlreadyExists) => {
                // Maybe from a try that could not finish. It is only used if it is of this person, it is seen by the
                // same people and it is still empty (sending refuses to write over anything).
                let owner = match &o.organization {
                    Some(org) => org.clone(),
                    None => self.account().ok_or(ErrorCode::NotSignedIn)?.login,
                };
                let name = RepoName::new(&owner, &new.name).map_err(failed)?;
                let there = github.repository(&name).map_err(failed)?;
                if there.visibility != wanted
                    || there.internal
                    || there.role < Some(forge::Role::Write)
                    || there.archived
                {
                    return Err(ApiError::new(ErrorCode::AlreadyExists).field("repo_name"));
                }
                there
            }
            Err(e) => return Err(failed(e)),
        };
        let remote = Remote {
            url: place.name.web_url(),
            host: "github.com".into(),
            owner: place.name.owner().to_owned(),
            repo: place.name.name().to_owned(),
            visibility: Some(o.visibility),
            role: Some(Role::Admin),
            id: place.id,
            whole_organization: false,
            shut: false,
            shut_to: None,
        };
        not_seen_by_more(&remote, &place)?;
        let url = self.sites.remote(&place.name.clone_url())?;
        let token = self.token()?;
        let access = Access {
            token: token.as_ref().map(|t| t.access().expose()),
            cancel: &self.offline,
        };
        let page = welcome(&manifest.name, &manifest.description, self.language());
        self.tidy(&o.library)?;
        self.forget_old_names(&o.library)?;
        // An AI can have written while GitHub answered.
        self.nothing_unseen_from_ai(&o.library, &allow)?;
        let by = self.account().ok_or(ErrorCode::NotSignedIn)?.login;
        let note = |version: &str| {
            let halfway = Halfway {
                remote: remote.clone(),
                version: version.to_owned(),
                by: by.clone(),
            };
            self.update_record(&o.library, |r| r.halfway = Some(halfway))
                .map_err(not_written)
        };
        match library.publish(&url, &self.writer(), &allow, &page, access, &note) {
            Ok(found) => {
                no_keys(&found)?;
                self.is_shared_now(&o.library, remote)
            }
            Err(e) => self.sharing_was_cut(&o.library, e),
        }
    }

    /// It failed, but it can have arrived before that. Then it is shared.
    fn sharing_was_cut(&self, id: &str, why: shelf::StoreError) -> ApiResult<()> {
        let is_taken = matches!(why, shelf::StoreError::AlreadyExists);
        if let Some(halfway) = self.record(id)?.halfway {
            if is_taken || was_refused(&why) {
                self.update_record(id, |r| r.halfway = None)?;
            } else {
                match self.finish_sharing(id) {
                    Ok(true) => return Ok(()),
                    Ok(false) => {}
                    Err(_) => return Err(halfway.left_behind()),
                }
            }
        }
        Err(if is_taken {
            ApiError::new(ErrorCode::AlreadyExists).field("repo_name")
        } else {
            store(why)
        })
    }

    pub(crate) fn unshare(&self, id: &str) -> ApiResult<LibraryInfo> {
        let record = self.record(id)?;
        if record.kind != LibraryKind::Shared && record.halfway.is_none() {
            return Err(ErrorCode::NotAllowed.into());
        }
        self.library(id)?.stop_sharing().map_err(store)?;
        lock(&self.syncing).remove(id);
        self.update_record(id, |r| {
            r.kind = LibraryKind::Local;
            r.remote = None;
            r.halfway = None;
        })?;
        self.system.changed(Changed::Libraries);
        Ok(self.info(&self.record(id)?))
    }

    /// What GitHub says now about a library: who can see it and what this person can do in it. `None`: it is at another
    /// site, or GitHub does not answer more questions for now.
    pub(crate) fn look_at(&self, known: &Remote) -> ApiResult<Option<Remote>> {
        let Some(repo) = known.repo() else {
            return Ok(None);
        };
        let (github, there) = self.look(|github| github.repository(&repo))?;
        match there {
            Ok(there) => Ok(Some(Remote {
                url: there.name.web_url(),
                host: known.host.clone(),
                owner: there.name.owner().to_owned(),
                repo: there.name.name().to_owned(),
                visibility: Some(visibility(there.visibility)),
                role: if github.token().is_some() {
                    // Nobody can change an archived one.
                    let role = |r| if there.archived { Role::Read } else { role(r) };
                    there.role.map(role)
                } else {
                    // GitHub does not know who asks: what this person can do is what it said the last time.
                    known.role
                },
                id: there.id.or(known.id),
                whole_organization: there.internal,
                shut: false,
                shut_to: None,
            })),
            // Without a session GitHub answers few questions an hour, and a public library can be read anyway.
            Err(forge::ForgeError::RateLimited { .. }) => Ok(None),
            Err(e) => Err(self.at_the_door(known, e)),
        }
    }

    /// Refuses to send something to a library that is no longer the one that this person knows, or that more
    /// people can see now. The next synchronization asks about it.
    pub(crate) fn same_place(&self, id: &str, there: &forge::Repository) -> ApiResult<()> {
        let known = self.same_library(id, there)?;
        not_seen_by_more(&known, there)
    }

    /// Refuses only if there is another library now with its name.
    pub(crate) fn same_library(&self, id: &str, there: &forge::Repository) -> ApiResult<Remote> {
        let known = self.record(id)?.remote.ok_or(ErrorCode::BadRequest)?;
        if known.id.is_some() && there.id.is_some() && known.id != there.id {
            return Err(ApiError::new(ErrorCode::NotAllowed).field("another_library"));
        }
        Ok(known)
    }

    /// The library of this computer that is the one of that address, or the one with that number of GitHub: its address
    /// changes with its name.
    pub(crate) fn already_here(&self, url: &str, number: Option<u64>) -> Option<String> {
        let is_it =
            |r: &Remote| r.url.eq_ignore_ascii_case(url) || (number.is_some() && r.id == number);
        let records = lock(&self.records);
        let here = records
            .iter()
            .find(|r| r.remote.as_ref().is_some_and(is_it));
        here.map(|r| r.id.clone())
    }

    pub(crate) fn join(&self, address: &str, site_is_known: bool) -> ApiResult<LibraryInfo> {
        self.online()?;
        let address = Address::parse(address).map_err(failed)?;
        // A site made to do harm can keep the program busy or fill the memory, and that cannot be limited.
        if !site_is_known && !is_known_site(address.host()) {
            return Err(ApiError::new(ErrorCode::NotAllowed).field("site"));
        }
        let (owner, repo) = match &address {
            Address::GitHub(a) => (a.repo.owner().to_owned(), a.repo.name().to_owned()),
            Address::Git(a) => (a.owner().to_owned(), a.name().to_owned()),
        };
        let mut remote = Remote {
            url: address.web_url(),
            host: address.host().to_owned(),
            owner,
            repo,
            visibility: None,
            role: None,
            id: None,
            whole_organization: false,
            shut: false,
            shut_to: None,
        };
        // Nothing is known of it yet: the address can be wrong, or the person has not been invited.
        let not_here = |e: ApiError| match (e.code, e.field.as_deref()) {
            (ErrorCode::NotFound, _) | (ErrorCode::NoAccess, Some("shut")) => {
                ErrorCode::NoAccess.into()
            }
            _ => e,
        };
        if let Some(now) = self.look_at(&remote).map_err(not_here)? {
            remote = now;
        }
        if self.already_here(&remote.url, remote.id).is_some() {
            return Err(ApiError::new(ErrorCode::AlreadyExists).field("url"));
        }
        // The name can have changed since the address was written.
        let clone_url = match remote.repo() {
            Some(repo) => repo.clone_url(),
            None => address.clone_url(),
        };
        let url = self.sites.remote(&clone_url)?;
        let id = format!("lib-{}", random_id()?);
        let token = self.password_for(&remote)?;
        let access = Access {
            token: token.as_ref().map(|t| t.access().expose()),
            cancel: &self.offline,
        };
        Library::join(&self.home.library(&id), &url, access).map_err(|e| match e {
            // Nobody entered with a session: the one of the person has nothing to do with this.
            shelf::StoreError::SignInAgain if token.is_none() => ErrorCode::NoAccess.into(),
            e => store(e),
        })?;
        let record = Record {
            id,
            kind: LibraryKind::Shared,
            trusted: false,
            remote: Some(remote),
            origin: None,
            halfway: None,
            allowed: Default::default(),
        };
        self.add_record(record.clone())?;
        self.system.changed(Changed::Libraries);
        Ok(self.info(&record))
    }
}
