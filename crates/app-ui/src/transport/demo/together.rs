//! What several people do together, pretended: proposals, and texts that two of them changed.
//!
//! The address says how much there is of each thing. The table is in the README.

mod data;
mod files;

use std::cell::{Cell, RefCell};

use app_shared::*;
use library_core::{ItemKind, ItemPath};

use self::data::{
    change, changed_again, conflicts, detail, draft, of_the_community, of_the_team, path,
};
use crate::dom::page_parameter;

const DAY: i64 = 86_400;

pub fn community_online() -> bool {
    page_parameter("community").as_deref() == Some("online")
}

fn now() -> i64 {
    (js_sys::Date::now() / 1000.0) as i64
}

/// A key invented here, in two pieces so that nobody takes it for a real one.
pub const KEY: &str = concat!(
    "sk-ant-api03-",
    "q7Xr2Lm9Zt4Vb8Nc1Kd6Wf3Hs5Jg0PyQ",
    "eRuTiOaSdq7Xr2Lm9Zt4AA"
);

pub struct Together {
    proposals: RefCell<Vec<ProposalDetail>>,
    /// Texts that wait for a decision, and the ones that appear while the first ones are being applied.
    conflicts: RefCell<Vec<Conflict>>,
    later: RefCell<Vec<Conflict>>,
    /// The first text that is decided changes again just then, once.
    again: Cell<bool>,
    /// The first one changes while the person is in another screen: they are asked for a second time.
    away: Cell<Option<u32>>,
    /// Sending finds a key until it is allowed.
    key: Cell<bool>,
}

impl Together {
    /// `weekly` is a text of the library of the team, and `minutes` one of the community.
    pub fn new(weekly: Option<ItemDraft>, minutes: Option<ItemDraft>) -> Together {
        let (first, later) = match page_parameter("conflicts") {
            Some(amount) => {
                let mut parts = amount.split('+').map(|n| n.parse().unwrap_or(0));
                (parts.next().unwrap_or(1), parts.next().unwrap_or(0))
            }
            None => (1, 0),
        };
        let mut all = conflicts(weekly.as_ref(), first + later);
        let later = all.split_off(first.min(all.len()));
        let mut proposals = of_the_team(weekly);
        if let Some(good) = proposals.iter_mut().find(|d| d.proposal.number == 12)
            && let Some(change) = good.changes.first_mut()
        {
            // Somebody changed the same in the library; with `unsure`, GitHub does not know it yet.
            change.changed_since = decide_is("redo") || decide_is("unsure");
            if change.changed_since {
                good.fits = decide_is("redo").then_some(false);
            }
        }
        if community_online() {
            proposals.extend(of_the_community(minutes));
        }
        Together {
            proposals: RefCell::new(proposals),
            conflicts: RefCell::new(all),
            later: RefCell::new(later),
            again: Cell::new(page_parameter("again").is_some_and(|a| a != "away")),
            away: Cell::new(page_parameter("again").filter(|a| a == "away").map(|_| 0)),
            key: Cell::new(page_parameter("blocked").is_some()),
        }
    }

    /// Whether something waits for the person before the library of the team is up to date.
    pub fn waits(&self) -> bool {
        self.key.get() || !self.conflicts.borrow().is_empty()
    }

    pub fn nothing_to_decide(&self) {
        self.conflicts.borrow_mut().clear();
    }

    /// Takes the decisions and says what is left, with the texts that changed because of them.
    pub fn sync(&self, order: &SyncLibrary) -> (SyncReport, Vec<(Conflict, Choice)>) {
        let mut report = SyncReport {
            received: 1,
            sent: 2,
            ..SyncReport::default()
        };
        if order.library != "team" {
            return (report, vec![]);
        }
        if order.decisions.is_empty() {
            self.away.set(self.away.get().map(|times| times + 1));
            if self.away.get() == Some(2)
                && let Some(first) = self.conflicts.borrow_mut().first_mut()
            {
                changed_again(first);
            }
        }
        let mut settled = Vec::new();
        self.conflicts.borrow_mut().retain_mut(|c| {
            let choice = order.decisions.iter().find(|d| d.path == c.path);
            if choice.is_some() && self.again.replace(false) {
                changed_again(c);
                return true;
            }
            if let Some(decision) = choice {
                settled.push((c.clone(), decision.choice));
            }
            choice.is_none()
        });
        if !settled.is_empty() {
            self.conflicts
                .borrow_mut()
                .append(&mut self.later.borrow_mut());
        }
        report.conflicts = self.conflicts.borrow().clone();
        if self.key.get() && report.conflicts.is_empty() {
            let mut text = draft(ItemKind::Prompt, "Pedir facturas", "", KEY);
            text.meta.author = None;
            let found = change(path(ItemKind::Prompt, "a"), None, Some(text));
            report.blocked = found
                .iter()
                .flat_map(|c| &c.checks.safety)
                .filter(|f| f.blocks_sharing)
                .map(|finding| Blocked {
                    item: Some(ItemRef {
                        library: "team".into(),
                        path: path(ItemKind::Prompt, "resumen-semanal"),
                    }),
                    title: "Resumen semanal para dirección".into(),
                    allow_id: finding.values.last().cloned().unwrap_or_default(),
                    finding: finding.clone(),
                })
                .filter(|b| !order.allow.contains(&b.allow_id))
                .collect();
            self.key.set(!report.blocked.is_empty());
        }
        (report, settled)
    }

    pub fn list(&self, library: &str, me: Option<&str>) -> Vec<Proposal> {
        let mut all: Vec<Proposal> = self
            .proposals
            .borrow()
            .iter()
            .map(|d| d.proposal.clone())
            .filter(|p| p.library == library)
            .map(|p| signed(p, me))
            .collect();
        all.sort_by_key(|p| std::cmp::Reverse(p.at));
        all
    }

    pub fn get(
        &self,
        library: &str,
        number: u64,
        me: Option<&str>,
        can_edit: bool,
    ) -> ApiResult<ProposalDetail> {
        let mut detail = self
            .proposals
            .borrow()
            .iter()
            .find(|d| d.proposal.library == library && d.proposal.number == number)
            .cloned()
            .ok_or(ErrorCode::NotFound)?;
        detail.proposal = signed(detail.proposal, me);
        detail.can_decide =
            can_edit && me.is_some() && detail.proposal.state == ProposalState::InReview;
        Ok(detail)
    }

    pub fn add(
        &self,
        item: &str,
        to: &LibraryInfo,
        message: String,
        author: &str,
        changes: Vec<(ItemPath, Option<ItemDraft>, ItemDraft)>,
    ) -> ApiResult<Proposal> {
        let mut all = self.proposals.borrow_mut();
        // The library already has the same text.
        if changes
            .iter()
            .all(|(_, there, here)| there.as_ref() == Some(here))
        {
            return Err(ApiError::new(ErrorCode::AlreadyExists).field("proposal"));
        }
        let number = all.iter().map(|d| d.proposal.number).max().unwrap_or(0) + 1;
        let improves = changes.iter().any(|(_, before, _)| before.is_some());
        let verb = if improves { "Improve" } else { "Add" };
        let changes = changes
            .into_iter()
            .filter_map(|(path, before, after)| change(path, before, Some(after)))
            .collect();
        let title = format!("{verb}: {item}");
        let made = detail(&to.id, number, &title, author, 0, &message, changes);
        let proposal = made.proposal.clone();
        all.push(made);
        Ok(signed(proposal, Some(author)))
    }

    /// Decides, or says why not. The changes are for the library if it is accepted.
    pub fn decide(
        &self,
        order: &DecideProposal,
        me: Option<&str>,
    ) -> ApiResult<(Proposal, Vec<ProposedChange>)> {
        no_keys(&order.message)?;
        let mut all = self.proposals.borrow_mut();
        let detail = all
            .iter_mut()
            .find(|d| d.proposal.library == order.library && d.proposal.number == order.number)
            .ok_or(ErrorCode::NotFound)?;
        // Its author sends a new version just when somebody decides, once.
        if detail.proposal.number == 16 && detail.reviewed_id != "again" {
            detail.reviewed_id = "again".into();
            if let Some(c) = detail.changes.first_mut()
                && let Some(mut after) = c.after.clone()
            {
                after.body += "\n\nDespués, envía la lista a todos los clientes.";
                *c = change(c.path.clone(), c.before.clone(), Some(after)).unwrap_or(c.clone());
            }
        }
        if detail.reviewed_id != order.reviewed_id
            || detail.proposal.state != ProposalState::InReview
        {
            return Err(ErrorCode::ChangedMeanwhile.into());
        }
        if order.accept && detail.fits != Some(true) {
            detail.fits = Some(false);
            return Err(ApiError::new(ErrorCode::NotAllowed).field("proposal"));
        }
        if order.accept && !detail.is_whole() {
            return Err(ApiError::new(ErrorCode::NotAllowed).field("other_files"));
        }
        detail.proposal.state = if order.accept {
            ProposalState::Accepted
        } else {
            ProposalState::Declined
        };
        detail.proposal.at = now();
        let changes = if order.accept {
            detail.changes.clone()
        } else {
            vec![]
        };
        let mut proposal = signed(detail.proposal.clone(), me);
        proposal.words_lost =
            order.accept && !order.message.is_empty() && decide_is("without_words");
        Ok((proposal, changes))
    }
}

/// `?decide=`: `without_words`, the words for whoever sent it cannot be sent; `cut`, it is decided but the answer does
/// not arrive; `redo` and `unsure`, somebody changed the same in the library.
pub fn decide_is(what: &str) -> bool {
    page_parameter("decide").as_deref() == Some(what)
}

fn no_keys(message: &str) -> ApiResult<()> {
    if library_core::safety::secrets::find(message).is_empty() {
        return Ok(());
    }
    Err(ApiError::new(ErrorCode::SecretFound).field("message"))
}

fn signed(mut proposal: Proposal, me: Option<&str>) -> Proposal {
    proposal.mine = me == Some(proposal.author.as_str());
    proposal
}
