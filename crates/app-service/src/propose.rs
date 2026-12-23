//! Proposing an item to a library of others, and deciding on what others propose.

use std::cell::RefCell;

use app_shared::*;
use library_core::safety::for_a_list;
use library_core::{ItemText, Lang, checks, diff};
use library_forge::{self as forge, NewProposal};
use library_store::{Access, Destination, ProposedSupport, ProposedText, Reviewed, SupportFile};

use crate::Service;
use crate::error::{forge as failed, store};
use crate::items::{compare_texts, draft_of};
use crate::leaving::{no_keys, without_keys};
use crate::left_behind::{SentBranch, was_refused};
use crate::libraries::random_id;

/// What goes under the message of a proposal, for whoever reads it in the browser.
fn signature() -> String {
    format!("---\nSent with [{APP_NAME}]({PROJECT_URL})")
}

/// The message as its author wrote it.
fn without_signature(message: &str) -> String {
    let message = message.replace("\r\n", "\n");
    let message = message.trim_end();
    message
        .strip_suffix(&signature())
        .unwrap_or(message)
        .trim()
        .to_owned()
}

fn proposal(library: &str, p: forge::Proposal, me: Option<&str>) -> Proposal {
    Proposal {
        library: library.to_owned(),
        number: p.number,
        title: for_a_list(&p.title),
        mine: me.is_some_and(|me| p.author.eq_ignore_ascii_case(me)),
        author: p.author,
        state: match p.state {
            forge::ProposalState::InReview => ProposalState::InReview,
            forge::ProposalState::Accepted => ProposalState::Accepted,
            forge::ProposalState::Declined => ProposalState::Declined,
        },
        at: p.closed_at.unwrap_or(p.created_at),
        url: p.url,
        words_lost: false,
    }
}

/// What was read, and what others had changed there until then.
fn reviewed_id(read: &Reviewed) -> String {
    format!("{} {}", read.id, read.over).trim_end().to_owned()
}

/// `open`: it still waits. If it was decided, what the library has today says nothing of it.
fn change(text: ProposedText, open: bool) -> ProposedChange {
    let ProposedText {
        path,
        before,
        after,
        changed_since,
    } = text;
    ProposedChange {
        path,
        lang: after
            .as_ref()
            .or(before.as_ref())
            .map_or(Lang::En, |t| t.lang),
        diff: compare_texts(before.as_ref(), after.as_ref()),
        checks: after.as_ref().map(checks::check).unwrap_or_default(),
        before: before.map(draft_of),
        after: after.map(draft_of),
        changed_since: open && changed_since,
    }
}

/// `of`: what its skill says of itself in each language. With none, the file is deleted and the skill is not there.
fn file_of_a_skill(
    of: &[ItemText],
    lang: Lang,
    open: bool,
    support: ProposedSupport,
) -> ProposedFile {
    let of = of.iter().find(|t| t.lang == lang).or(of.first());
    let text = |f: &Option<SupportFile>| f.as_ref().and_then(|f| f.text.clone());
    let (old, new) = (text(&support.before), text(&support.after));
    let findings = match (&support.after, of) {
        (Some(_), Some(of)) => checks::support_file(of, &support.file, new.as_deref()),
        _ => Vec::new(),
    };
    ProposedFile {
        title: of.map_or_else(|| support.item.slug.clone(), |t| for_a_list(&t.meta.title)),
        diff: match (&old, &new) {
            (Some(old), Some(new)) => diff::compare(old, new),
            _ => Vec::new(),
        },
        path: support.item,
        file: support.file,
        before: support.before.map(shown),
        after: support.after.map(shown),
        findings,
        changed_since: open && support.changed_since,
    }
}

fn shown(file: SupportFile) -> FileText {
    FileText {
        text: file.text,
        size: u32::try_from(file.size).unwrap_or(u32::MAX),
    }
}

impl Service {
    fn me(&self) -> Option<String> {
        self.account().map(|a| a.login)
    }

    pub(crate) fn send_proposal(&self, o: ProposeItem) -> ApiResult<Proposal> {
        let allow = self.allowed_in(&o)?;
        without_keys("message", &o.message, &allow)?;
        let _one = self.sending();
        let (_, repo) = self.shared(&o.to_library)?;
        let ready = self.ready(&o)?;
        ready.was_looked_at(&allow)?;

        let github = self.github()?;
        if github.token().is_none() {
            return Err(ErrorCode::NotSignedIn.into());
        }
        let by = self.me().ok_or(ErrorCode::NotSignedIn)?;
        self.take_back_branches();
        let there = self.at_github(&github, &o.to_library, &repo)?;
        self.same_place(&o.to_library, &there)?;
        if there.archived || !there.takes_proposals {
            return Err(ApiError::new(ErrorCode::NotAllowed).field("no_proposals"));
        }
        // It says nothing of the item: a branch stays in the copy, where everybody sees its name.
        let branch = format!("proposal/{}", &random_id()?[..12]);
        // The place where it was sent, to take it away if the last step fails.
        let sent_to: RefCell<Option<SentBranch>> = RefCell::new(None);
        let refused: RefCell<Option<ApiError>> = RefCell::new(None);
        let private_of_an_organization =
            there.of_organization && there.visibility != forge::Visibility::Public;
        let copy = || {
            // Who can write there does not need a copy.
            let copy = if there.role >= Some(forge::Role::Write) {
                Ok(there.name.clone())
            } else {
                github.fork(&there.name).map_err(|e| match e {
                    // They can read it: what is not allowed is the copy.
                    forge::ForgeError::NoAccess if private_of_an_organization => {
                        ApiError::new(ErrorCode::NotAllowed).field("no_copies")
                    }
                    e => failed(e),
                })
            };
            copy.and_then(|copy| {
                let url = self.sites.remote(&copy.clone_url())?;
                let sent = SentBranch {
                    library: there.name.clone(),
                    copy,
                    branch: branch.clone(),
                    by: by.clone(),
                };
                self.note_branch(&sent)?;
                sent_to.replace(Some(sent));
                Ok(url)
            })
            .map_err(|e| {
                refused.replace(Some(e));
                library_store::StoreError::Cancelled
            })
        };
        let token = self.token()?;
        let access = Access {
            token: token.as_ref().map(|t| t.access().expose()),
            cancel: &self.offline,
        };
        let found = self.library(&o.to_library)?.send_proposal(
            &self.sites.remote(&there.name.clone_url())?,
            // The copy is made when the change is ready and nothing stops it.
            Destination {
                url: &copy,
                branch: &branch,
            },
            &self.writer(),
            &allow,
            access,
            |d| ready.write(d),
        );
        let sent_to = sent_to.into_inner();
        let found = match (found, refused.into_inner(), &sent_to) {
            (Ok(found), _, _) => found,
            (_, Some(e), _) => return Err(e),
            (Err(library_store::StoreError::AlreadyExists), _, sent) => {
                // It was not sent over what somebody had there.
                sent.iter().for_each(|sent| self.forget_branch(sent));
                return Err(ApiError::new(ErrorCode::AlreadyExists).field("proposal"));
            }
            (Err(e), _, Some(sent)) if was_refused(&e) => {
                self.forget_branch(sent);
                return Err(store(e));
            }
            // Whatever else failed, it can have arrived before.
            (Err(e), _, Some(sent)) => return Err(self.take_back(&github, sent, store(e))),
            (Err(e), _, None) => return Err(store(e)),
        };
        no_keys(&found)?;
        let sent_to = sent_to.ok_or(ErrorCode::Internal)?;
        let verb = if ready.original.is_some() {
            "Improve"
        } else {
            "Add"
        };
        let sent = github.propose(
            &there.name,
            &NewProposal {
                title: format!("{verb}: {}", ready.title),
                message: format!("{}\n\n{}", o.message.trim(), signature())
                    .trim_start()
                    .to_owned(),
                from: sent_to.copy.clone(),
                branch,
                into: there.default_branch.clone(),
            },
        );
        let lost = match sent {
            Ok(sent) => {
                self.forget_branch(&sent_to);
                return Ok(proposal(&o.to_library, sent, Some(by.as_str())));
            }
            Err(e) => e,
        };
        // The answer was lost, not always the proposal.
        if let forge::ForgeError::NoConnection(_) | forge::ForgeError::BadAnswer(_) = lost {
            match github.proposal_from(&there.name, &sent_to.copy, &sent_to.branch) {
                Ok(None) => {}
                Ok(Some(sent)) => {
                    self.forget_branch(&sent_to);
                    return Ok(proposal(&o.to_library, sent, Some(by.as_str())));
                }
                Err(_) => return Err(sent_to.left_behind()),
            }
        }
        Err(self.take_back(&github, &sent_to, failed(lost)))
    }

    pub(crate) fn proposals(&self, id: &str) -> ApiResult<Vec<Proposal>> {
        let (record, repo) = self.shared(id)?;
        let known = record.remote.ok_or(ErrorCode::BadRequest)?;
        let me = self.me();
        let (_, list) = self.look(|github| github.proposals(&repo))?;
        Ok(list
            .map_err(|e| self.at_the_door(&known, e))?
            .into_iter()
            .map(|p| proposal(id, p, me.as_deref()))
            .collect())
    }

    /// The proposal exactly as it is now, with everything it changes.
    fn look_at_proposal(&self, id: &str, number: u64) -> ApiResult<(forge::Proposal, Reviewed)> {
        let (record, repo) = self.shared(id)?;
        let remote = record.remote.ok_or(ErrorCode::BadRequest)?;
        let (github, there) = self.look(|github| github.proposal(&repo, number))?;
        let there = match there {
            // The one that is missing can be the proposal or the whole library.
            Err(e @ forge::ForgeError::NotFound) => {
                self.at_github(&github, id, &repo)?;
                return Err(failed(e));
            }
            there => there.map_err(failed)?,
        };
        let token = self.password_for(&remote)?;
        let access = Access {
            token: token.as_ref().map(|t| t.access().expose()),
            cancel: &self.offline,
        };
        let read = self
            .library(id)?
            .read_proposal(&self.sites.remote(&repo.clone_url())?, number, access)
            .map_err(store)?;
        // Between one question and the other its author can have changed it.
        if read.id != there.head_sha {
            return Err(ErrorCode::ChangedMeanwhile.into());
        }
        Ok((there, read))
    }

    pub(crate) fn proposal(&self, id: &str, number: u64) -> ApiResult<ProposalDetail> {
        let (there, read) = self.look_at_proposal(id, number)?;
        let record = self.record(id)?;
        let open = there.state == forge::ProposalState::InReview;
        let since = read.texts.iter().any(|t| t.changed_since)
            || read.support.iter().any(|f| f.changed_since);
        let fits = match there.fits {
            _ if !open => None,
            // GitHub works it out after the first question.
            None if since => self.whether_it_fits(id, number, &read.id),
            fits => fits,
        };
        let reviewed_id = reviewed_id(&read);
        let lang = self.language();
        let skills = read.skills;
        let of = |f: &ProposedSupport| skills.get(&f.item).map_or(&[][..], Vec::as_slice);
        Ok(ProposalDetail {
            message: without_signature(&there.message),
            proposal: proposal(id, there, self.me().as_deref()),
            changes: (read.texts.into_iter()).map(|t| change(t, open)).collect(),
            files: (read.support.into_iter())
                .map(|f| file_of_a_skill(of(&f), lang, open, f))
                .collect(),
            can_decide: open && record.remote.and_then(|r| r.role) >= Some(Role::Write),
            other_files: read.other_files,
            fits,
            reviewed_id,
        })
    }

    fn whether_it_fits(&self, id: &str, number: u64, read: &str) -> Option<bool> {
        let (_, repo) = self.shared(id).ok()?;
        let (_, now) = self.look(|github| github.proposal(&repo, number)).ok()?;
        now.ok().filter(|now| now.head_sha == read)?.fits
    }

    pub(crate) fn decide(&self, o: DecideProposal) -> ApiResult<Proposal> {
        without_keys("message", &o.message, &self.allowed(&o.library)?)?;
        let (_, repo) = self.shared(&o.library)?;
        let github = self.github()?;
        self.same_place(&o.library, &self.at_github(&github, &o.library, &repo)?)?;
        if !o.accept {
            let there = github
                .decline(&repo, o.number, Some(o.message.as_str()))
                .map_err(failed)?;
            return Ok(proposal(&o.library, there, self.me().as_deref()));
        }
        let (mut there, read) = self.look_at_proposal(&o.library, o.number)?;
        if reviewed_id(&read) != o.reviewed_id {
            return Err(ErrorCode::ChangedMeanwhile.into());
        }
        // What the program cannot show, it does not accept: it could be anything.
        if !read.is_whole() {
            return Err(ApiError::new(ErrorCode::NotAllowed).field("other_files"));
        }
        github.accept(&repo, o.number, &read.id).map_err(failed)?;
        // It is accepted: nothing of what goes wrong from here on undoes it, and saying that it failed would be a lie.
        let words_lost =
            !o.message.trim().is_empty() && github.comment(&repo, o.number, &o.message).is_err();
        // So that what was accepted is seen here. If it cannot be now, the next synchronization will bring it.
        let _ = self.sync(&o.library, &[], Vec::new(), None);
        match github.proposal(&repo, o.number) {
            Ok(now) => there = now,
            Err(_) => there.state = forge::ProposalState::Accepted,
        }
        Ok(Proposal {
            words_lost,
            ..proposal(&o.library, there, self.me().as_deref())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_signature_is_only_for_the_browser() {
        for written in ["", "Shorter, so that people read it.", "One\n\n---\nTwo"] {
            let sent = format!("{written}\n\n{}", signature());
            assert_eq!(without_signature(sent.trim_start()), written);
            assert_eq!(without_signature(&sent.replace('\n', "\r\n")), written);
        }
    }
}
