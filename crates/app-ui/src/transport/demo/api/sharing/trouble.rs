//! What can go wrong while sharing: the questions before synchronizing, and the failures that have their own way out.

use super::*;

/// The failure that a word of the address, or the name of a library, asks for.
pub(super) fn failure(word: &str) -> Option<ApiError> {
    let is = |code: ErrorCode, field: &str| Some(ApiError::new(code).field(field));
    match word {
        "failed" | "nowhere" => Some(ErrorCode::NoConnection.into()),
        "signed-out" => Some(ErrorCode::SignInAgain.into()),
        "out" => is(ErrorCode::NoAccess, "shut"),
        "gone" => is(ErrorCode::NotFound, "library"),
        "slow" => is(ErrorCode::NoConnection, "time"),
        "clock" => Some(
            ApiError::new(ErrorCode::RemoteFailed)
                .field("certificate")
                .detail("its certificate is not valid"),
        ),
        "newer" => is(ErrorCode::BadLibrary, "newer"),
        "huge" => Some(ErrorCode::TooBig.into()),
        "busy" => Some(ErrorCode::ChangedMeanwhile.into()),
        "closed" => Some(
            ApiError::new(ErrorCode::BadLibrary)
                .field("folder")
                .detail("missing piece: object not found"),
        ),
        _ => None,
    }
}

/// The one of the library of the team, if the address says that something changed there.
fn question() -> Option<SyncQuestion> {
    let is = |w: &str| word("team", w);
    let many = |here| SyncQuestion::ManyGone {
        items: 12,
        of: 20,
        here,
        which: "12".into(),
    };
    if is("now-public") {
        Some(SyncQuestion::NowPublic)
    } else if is("now-organization") {
        Some(SyncQuestion::NowOrganization)
    } else if is("again") || is("replaced") {
        Some(SyncQuestion::StartedAgain {
            gone: if is("again") { 2 } else { 1 },
            another_library: is("replaced"),
            which: "start".into(),
        })
    } else if is("emptied") || is("missing") {
        Some(many(is("missing")))
    } else {
        None
    }
}

/// A first sharing that was cut: nobody knows whether it arrived.
pub(super) struct Halfway {
    there: RemoteInfo,
    arrived: bool,
}

impl Halfway {
    fn left_behind(&self) -> ApiError {
        ApiError::new(ErrorCode::RemoteFailed)
            .field("left_behind")
            .detail(&self.there.url)
    }
}

impl Demo {
    /// Leaves the library as it stays when the connection breaks in the middle of sending it.
    pub(super) fn cut(&self, library: &str, there: RemoteInfo, arrived: bool) -> ApiError {
        let halfway = Halfway { there, arrived };
        let error = halfway.left_behind();
        let failed = error.clone();
        let _ = self.change_library(library, |l| l.sync = SyncState::Failed { error: failed });
        self.sharing
            .halfway
            .borrow_mut()
            .insert(library.into(), halfway);
        error
    }

    /// Looks whether it had arrived, as the program does before anything else. `None`: it was not halfway.
    pub(super) fn finish_sharing(&self, library: &str) -> Option<ApiResult<LibraryInfo>> {
        let all = &self.sharing.halfway;
        if let Some(halfway) = all.borrow().get(library)
            && word("libraries", "cut-unknown")
        {
            return Some(Err(halfway.left_behind()));
        }
        let Halfway { there, arrived } = all.borrow_mut().remove(library)?;
        if arrived {
            return Some(self.now_shared(library, there, false));
        }
        Some(self.change_library(library, |l| l.sync = SyncState::LocalOnly))
    }

    /// Whether its first sharing was cut and it is not known how that ended.
    pub fn is_halfway(&self, library: &str) -> bool {
        self.sharing.halfway.borrow().contains_key(library)
    }

    pub fn forget_halfway(&self, library: &str) {
        self.sharing.halfway.borrow_mut().remove(library);
    }

    /// Why nobody is invited or taken out: it is not the library that the person knew, and they have not answered yet.
    pub(super) fn asks_before(&self, library: &str) -> ApiResult<()> {
        let pending = library == "team" && self.sharing.answers.get() == 0;
        let field = match question().filter(|_| pending) {
            Some(SyncQuestion::NowPublic) => "now_public",
            Some(SyncQuestion::NowOrganization) => "now_organization",
            Some(SyncQuestion::StartedAgain {
                another_library: true,
                ..
            }) => "another_library",
            _ => return Ok(()),
        };
        Err(ApiError::new(ErrorCode::NotAllowed).field(field))
    }

    /// With `later` it does not know until it synchronizes.
    pub(super) fn first_question(&self) -> Option<SyncQuestion> {
        question().filter(|_| !word("team", "later"))
    }

    /// Nothing goes to a library that is not as the person knew it, until they synchronize and answer.
    pub fn same_place(&self, library: &str) -> ApiResult<()> {
        if library != "team" || self.sharing.answers.get() > 0 {
            return Ok(());
        }
        let field = match question() {
            Some(SyncQuestion::NowPublic) => "now_public",
            Some(SyncQuestion::NowOrganization) => "now_organization",
            Some(SyncQuestion::StartedAgain {
                another_library: true,
                ..
            }) => "another_library",
            _ => return Ok(()),
        };
        Err(ApiError::new(ErrorCode::NotAllowed).field(field))
    }

    /// Stops to ask, as the program does: only a yes to the same question is an answer.
    pub(super) fn asks_first(&self, order: &SyncLibrary) -> Option<ApiResult<SyncReport>> {
        let answered = &self.sharing.answers;
        let mut now = match self.library(&order.library).ok()?.sync {
            SyncState::Asks { question } => question,
            _ if order.library == "team" && answered.get() == 0 => question()?,
            _ => return None,
        };
        if order.accept.as_ref() == Some(&now) {
            answered.set(answered.get() + 1);
            let left = match &now {
                // Somebody goes on deleting while the person reads.
                SyncQuestion::ManyGone {
                    items, of, here, ..
                } if word("team", "moving") && answered.get() == 1 => {
                    Some(SyncQuestion::ManyGone {
                        items: items + 2,
                        of: *of,
                        here: *here,
                        which: "14".into(),
                    })
                }
                SyncQuestion::NowPublic if word("team", "moving") => {
                    Some(SyncQuestion::StartedAgain {
                        gone: 0,
                        another_library: false,
                        which: "later".into(),
                    })
                }
                _ => None,
            };
            let Some(next) = left else {
                return Some(self.goes_on(&order.library, &now));
            };
            now = next;
        }
        let question = now.clone();
        let stopped = |l: &mut LibraryInfo| l.sync = SyncState::Asks { question };
        Some(
            self.change_library(&order.library, stopped)
                .map(|_| SyncReport {
                    question: Some(now),
                    ..SyncReport::default()
                }),
        )
    }

    fn goes_on(&self, library: &str, answered: &SyncQuestion) -> ApiResult<SyncReport> {
        let gone = match answered {
            SyncQuestion::StartedAgain { gone, .. } => *gone,
            SyncQuestion::ManyGone { items, .. } => *items,
            SyncQuestion::NowPublic | SyncQuestion::NowOrganization => 0,
        };
        if gone > 0 {
            self.throw_away(library);
            announce(Changed::Library { id: library.into() });
        }
        self.change_library(library, |l| {
            l.sync = SyncState::UpToDate { at: Some(now()) };
            match (answered, &mut l.remote) {
                (SyncQuestion::NowPublic, Some(there)) => {
                    there.visibility = Some(Visibility::Public);
                }
                (SyncQuestion::NowOrganization, Some(there)) => there.whole_organization = true,
                _ => {}
            }
            if let SyncQuestion::StartedAgain {
                another_library: true,
                ..
            } = answered
            {
                l.trusted = false;
            }
        })?;
        Ok(SyncReport {
            received: gone.max(1),
            ..SyncReport::default()
        })
    }
}
