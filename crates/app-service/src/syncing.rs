//! Keeping a shared library equal in the computers of its people: when, what is asked and what is told.

use app_shared::*;
use library_core::ItemText;
use library_core::place::{self, Place};
use library_core::safety::for_a_list;
use library_store::{self as shelf, Access, Question, SyncOutcome, SyncRequest};

use crate::catalog::title_to_show;
use crate::community::changes_seen;
use crate::door::not_there;
use crate::error::{fail, store};
use crate::items::{compare_texts, draft_of};
use crate::libraries::{COMMUNITY, can_edit};
use crate::page::next_page;
use crate::sharing::{blocked, is_known_site, now_seen_by_more};
use crate::state::{Record, Remote};
use crate::{Service, lock};

fn asks(q: Question) -> SyncQuestion {
    match q {
        Question::StartedAgain {
            gone,
            another_library,
            which,
        } => SyncQuestion::StartedAgain {
            gone,
            another_library,
            which,
        },
        Question::ManyGone {
            items,
            of,
            here,
            which,
        } => SyncQuestion::ManyGone {
            items,
            of,
            here,
            which,
        },
    }
}

fn accepts(q: SyncQuestion) -> Option<Question> {
    match q {
        SyncQuestion::NowPublic | SyncQuestion::NowOrganization => None,
        SyncQuestion::StartedAgain {
            gone,
            another_library,
            which,
        } => Some(Question::StartedAgain {
            gone,
            another_library,
            which,
        }),
        SyncQuestion::ManyGone {
            items,
            of,
            here,
            which,
        } => Some(Question::ManyGone {
            items,
            of,
            here,
            which,
        }),
    }
}

/// The language in which two versions differ, to show that one.
fn that_differs(
    mine: &shelf::Side,
    theirs: &shelf::Side,
    wanted: library_core::Lang,
) -> (Option<ItemText>, Option<ItemText>) {
    let of = |side: &shelf::Side, lang| side.iter().flatten().find(|t| t.lang == lang).cloned();
    let mut langs = vec![wanted];
    langs.extend(
        library_core::Lang::ALL
            .iter()
            .copied()
            .filter(|l| *l != wanted),
    );
    langs
        .into_iter()
        .map(|l| (of(mine, l), of(theirs, l)))
        .find(|(m, t)| m != t)
        .unwrap_or_else(|| {
            (
                mine.iter().flatten().next().cloned(),
                theirs.iter().flatten().next().cloned(),
            )
        })
}

/// The files of an item that are different and are not in the text that is shown: the support ones, by their name, and its
/// other languages.
fn other_files(c: &shelf::Conflict, shown: Option<library_core::Lang>) -> Vec<String> {
    let in_lang =
        |side: &shelf::Side, lang| side.iter().flatten().find(|t| t.lang == lang).cloned();
    let differ: Vec<library_core::Lang> = library_core::Lang::ALL
        .iter()
        .copied()
        .filter(|l| Some(*l) != shown && in_lang(&c.mine, *l) != in_lang(&c.theirs, *l))
        .collect();
    let of = |path: &String| match place::understand(path) {
        Some(Place::Text { lang, .. }) => lang,
        _ => None,
    };
    let named: Vec<library_core::Lang> = c.files.iter().filter_map(of).collect();
    c.files
        .iter()
        .filter_map(|path| match place::understand(path)? {
            Place::Support { file, .. } => Some(file),
            Place::Text { lang: Some(l), .. } => differ.contains(&l).then(|| path.clone()),
            // The main text of a skill: its language is the one that no other file has.
            Place::Text { lang: None, .. } => {
                let main = differ.iter().any(|l| !named.contains(l));
                main.then(|| path.clone())
            }
            _ => None,
        })
        .collect()
}

impl Service {
    /// How the synchronization of a library is, without asking anybody, and how many changes are only here.
    pub(crate) fn sync_state(&self, record: &Record) -> (SyncState, u32) {
        let doing = lock(&self.syncing).get(&record.id).cloned();
        // Also while it is shared for the first time.
        if doing == Some(SyncState::Syncing) {
            let before = lock(&self.unsent).get(&record.id).copied();
            return (SyncState::Syncing, before.unwrap_or(0));
        }
        if let Some(halfway) = &record.halfway {
            let error = halfway.left_behind();
            return (SyncState::Failed { error }, 0);
        }
        let Some(remote) = &record.remote else {
            return (SyncState::LocalOnly, 0);
        };
        let Ok(library) = self.library(&record.id) else {
            return (doing.unwrap_or_default(), 0);
        };
        let pending = library.pending();
        let unsent = pending
            .as_ref()
            .map_or(0, |(changes, items)| changes + items);
        let who = self.account();
        let state = match (doing, pending) {
            (Some(asks @ SyncState::Asks { .. }), _) => asks,
            // Whatever failed later, and also after opening the program again.
            _ if remote.is_shut_to(who.as_ref()) => SyncState::Failed {
                error: not_there(remote, who.as_ref()),
            },
            (Some(state), _) => state,
            (None, Ok((_, items))) if items > 0 => SyncState::NeedsDecision { items },
            // Also for who cannot send: what they wrote is only here, and they have to know it.
            (None, Ok((changes, _))) if changes > 0 => SyncState::Pending { changes },
            (None, Ok(_)) => SyncState::UpToDate {
                at: library.synced_at(),
            },
            (None, Err(e)) => SyncState::Failed { error: store(e) },
        };
        (state, unsent)
    }

    fn clone_url(remote: &Remote) -> String {
        match remote.repo() {
            Some(repo) => repo.clone_url(),
            None => format!("{}.git", remote.url),
        }
    }

    pub(crate) fn sync(
        &self,
        id: &str,
        decisions: &[Decision],
        allow: Vec<String>,
        accept: Option<SyncQuestion>,
    ) -> ApiResult<SyncReport> {
        self.online()?;
        if self.record(id)?.halfway.is_some() {
            let _one = self.sending();
            self.finish_sharing(id)?;
            return Ok(SyncReport::default());
        }
        let record = self.record(id)?;
        if record.remote.is_none() {
            return Err(ErrorCode::BadRequest.into());
        }
        let (_, unsent) = self.sync_state(&record);
        {
            let mut syncing = lock(&self.syncing);
            if syncing.get(id) == Some(&SyncState::Syncing) {
                return Err(fail(
                    ErrorCode::ChangedMeanwhile,
                    "it is already being synchronized",
                ));
            }
            syncing.insert(id.to_owned(), SyncState::Syncing);
            lock(&self.unsent).insert(id.to_owned(), unsent);
        }
        self.system.changed(Changed::Libraries);
        let community = (id == COMMUNITY).then(|| self.snapshot(id, false));
        let mut result = self.noticing(Some(id), || {
            self.tidy(id)
                .and_then(|()| self.sync_now(id, decisions, allow, accept))
        });
        {
            let mut syncing = lock(&self.syncing);
            match &result {
                Ok(SyncReport {
                    question: Some(question),
                    ..
                }) => {
                    let question = question.clone();
                    syncing.insert(id.to_owned(), SyncState::Asks { question })
                }
                Ok(_) => syncing.remove(id),
                Err(error) => syncing.insert(
                    id.to_owned(),
                    SyncState::Failed {
                        error: error.clone(),
                    },
                ),
            };
        }
        // What arrived has to be seen even when something else failed at the end.
        let now = self.snapshot(id, true);
        if let (Some(Ok(before)), Ok(now), Ok(report)) = (community, now, &mut result) {
            // What waits there for a test or for a person has not arrived for anybody.
            report.received = changes_seen(&before, &now);
        }
        self.changed(id);
        self.system.changed(Changed::Libraries);
        result
    }

    fn sync_now(
        &self,
        id: &str,
        decisions: &[Decision],
        allow: Vec<String>,
        accept: Option<SyncQuestion>,
    ) -> ApiResult<SyncReport> {
        let allow = self.allow(id, allow)?;
        let known = self.record(id)?.remote.ok_or(ErrorCode::BadRequest)?;
        let looked = self.look_at(&known)?;
        let another_library = looked.as_ref().and_then(|now| Some(now.id? != known.id?));
        let is_checked = looked.is_some();
        let mut now = looked.unwrap_or_else(|| known.clone());
        // What GitHub says is written down, except what the person has to know first: that would hide the change.
        let question = now_seen_by_more(&known, now.visibility, now.whole_organization)
            .filter(|q| accept.as_ref() != Some(q));
        if question.is_some() {
            now.visibility = known.visibility;
            now.whole_organization = known.whole_organization;
        }
        self.update_record(id, |r| match &mut r.remote {
            Some(r) if another_library == Some(true) => {
                r.visibility = now.visibility;
                r.whole_organization = now.whole_organization;
                r.shut = false;
            }
            r => *r = Some(now.clone()),
        })?;
        if question.is_some() {
            return Ok(SyncReport {
                question,
                ..SyncReport::default()
            });
        }
        if let Some(SyncQuestion::StartedAgain {
            another_library: true,
            ..
        }) = accept
        {
            // The trust was in the other one.
            self.update_record(id, |r| r.trusted = false)?;
        }
        let library = self.library(id)?;
        let url = self.sites.remote(&Self::clone_url(&now))?;
        let token = self.password_for(&now)?;
        let record = Record {
            remote: Some(now.clone()),
            ..self.record(id)?
        };
        // Without a session nobody can send. And if GitHub could not say who sees a private library, it waits.
        let can_send = can_edit(&record)
            && token.is_some()
            && (is_checked || now.visibility == Some(Visibility::Public));
        let decisions: Vec<shelf::Decision> = decisions
            .iter()
            .map(|d| shelf::Decision {
                path: d.path.clone(),
                choice: match d.choice {
                    Choice::Mine => shelf::Choice::Mine,
                    Choice::Theirs => shelf::Choice::Theirs,
                    Choice::Both => shelf::Choice::Both,
                },
                seen: d.seen.clone(),
            })
            .collect();
        let outcome = library
            .sync(&SyncRequest {
                url: &url,
                access: Access {
                    token: token.as_ref().map(|t| t.access().expose()),
                    cancel: &self.offline,
                },
                who: &self.writer(),
                can_send,
                came_with_the_program: record.kind == LibraryKind::Community,
                another_library,
                accept: accept.and_then(accepts),
                decisions: &decisions,
                allow: &allow,
                page: Some(&next_page),
            })
            .map_err(|e| match e {
                // Nobody entered with a session, so it is the library that does not open.
                shelf::StoreError::SignInAgain | shelf::StoreError::NoAccess if token.is_none() => {
                    not_there(&now, self.account().as_ref())
                }
                e => store(e),
            })?;
        now.shut = false;
        if let Some(sent) = &outcome.about {
            self.follow_the_page(id, &now, sent);
        }
        if outcome.question.is_none() {
            self.update_record(id, |r| r.remote = Some(now))?;
        }
        Ok(self.report(id, outcome))
    }

    fn report(&self, id: &str, outcome: SyncOutcome) -> SyncReport {
        let lang = self.language();
        let conflicts = outcome
            .conflicts
            .into_iter()
            .map(|c| {
                let (mine, theirs) = that_differs(&c.mine, &c.theirs, lang);
                let shown = mine.as_ref().or(theirs.as_ref()).map(|t| t.lang);
                Conflict {
                    files: other_files(&c, shown),
                    seen: c.seen,
                    title: mine.as_ref().or(theirs.as_ref()).map_or_else(
                        || c.path.slug.clone(),
                        |t| title_to_show(&t.meta.title, &c.path),
                    ),
                    diff: compare_texts(mine.as_ref(), theirs.as_ref()),
                    path: c.path,
                    mine: mine.map(draft_of),
                    theirs: theirs.map(draft_of),
                    their_author: c.their_author.map(|name| for_a_list(&name)),
                    their_at: c.their_at,
                }
            })
            .collect();
        SyncReport {
            received: outcome.received,
            sent: outcome.sent,
            question: outcome.question.map(asks),
            conflicts,
            blocked: blocked(id, outcome.blocked),
            ignored: outcome
                .ignored
                .into_iter()
                .map(|p| SkippedFile {
                    path: p.path,
                    reason: p.reason.into(),
                })
                .collect(),
        }
    }

    /// Brings and sends the changes of every shared library, one after another. The desktop calls it from time to time.
    pub fn sync_all(&self) {
        if self.online().is_ok() {
            self.end_what_was_cut();
        }
        let mut shared: Vec<(bool, String)> = lock(&self.records)
            .iter()
            .filter_map(|r| {
                let known = is_known_site(&r.remote.as_ref()?.host);
                self.goes_alone(&r.id, known)
                    .then(|| (!known, r.id.clone()))
            })
            .collect();
        // First the sites that somebody looks after: another one can make the rest wait.
        shared.sort_by_key(|(other, _)| *other);
        for (_, id) in shared {
            if self.online().is_err() {
                return;
            }
            // Each library remembers its own failure, and the interface shows it.
            let _ = self.sync(&id, &[], Vec::new(), None);
        }
    }

    /// Whether a library is synchronized without the person asking for it. Not if it waits for an answer, nor if it was
    /// too big or its site did not finish: trying again and again would only repeat it.
    fn goes_alone(&self, id: &str, is_known_site: bool) -> bool {
        match lock(&self.syncing).get(id) {
            Some(SyncState::Asks { .. }) => false,
            Some(SyncState::Failed { error }) => {
                let time = error.field.as_deref() == Some("time");
                error.code != ErrorCode::TooBig && (is_known_site || !time)
            }
            _ => true,
        }
    }
}
