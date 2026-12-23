//! What is said before proposing an item is the same that stops it.

use library_core::Lang;

use super::*;
use crate::safe_ai::{MINE, new, open_to_ai, shelf_of};
use library_mcp::Shelf;

/// Without the name that it gets in the other library, nothing in it looks like a key.
const TITLE: &str = "Sk 3f9a2c71b0de4586a7c1e2d3b4f50697";

impl Proposing {
    fn check(&self, item: &ItemRef, message: &str, allow: Vec<String>) -> SharingCheck {
        let proposal = ProposeItem {
            item: item.clone(),
            to_library: self.hers.clone(),
            message: message.into(),
            improve_original: false,
            allow,
        };
        self.bea.ask(CheckProposal { proposal }).unwrap()
    }
}

#[test]
fn what_stops_a_proposal_is_said_before_with_the_way_to_allow_it() {
    let p = proposing();
    let item = p
        .bea
        .save(MINE, ItemKind::Prompt, "First", "Call Ana: 612 345 678.")
        .card
        .item;
    let item = origins::retitle(&p.bea, &item, TITLE).card.item;
    let item = p.bea.item(&item).card.item;
    let library = p.hers.clone();
    let there = p.bea.ask(CheckSharing { library }).unwrap();
    assert_eq!(there, SharingCheck::default(), "it is not of that library");
    let asked = p.world.github.lines().len();

    let message = format!("With my key {KEY}");
    let check = p.check(&item, &message, vec![]);
    let said: Vec<_> = check
        .blocked
        .iter()
        .map(|b| (b.item.as_ref(), b.finding.field.as_deref()))
        .collect();
    let of = |field| (Some(&item), Some(field));
    assert_eq!(said, [of("message"), of("file_name")]);
    assert_eq!(check.to_look_at.len(), 1);
    assert_eq!(check.to_look_at[0].finding.code, "personal_data");
    assert_eq!(p.world.github.lines().len(), asked, "nothing is sent");

    // Each one is exactly what stops it.
    let ids: Vec<String> = check.blocked.iter().map(|b| b.allow_id.clone()).collect();
    for (allow, field) in [(&ids[..0], "message"), (&ids[..1], "file_name")] {
        let no = p.propose_item(&item, &message, allow.to_vec()).unwrap_err();
        let no = (no.code, no.field.as_deref());
        assert_eq!(no, (ErrorCode::SecretFound, Some(field)));
    }
    assert_eq!(p.check(&item, &message, ids.clone()).blocked, []);
    p.pulls(Reply::json(201, pull("open", "x")));
    p.propose_item(&item, &message, ids).unwrap();
}

#[test]
fn the_first_proposal_to_the_community_is_looked_at_too() {
    let world = World {
        community: Some("https://github.com/acme/team".into()),
        ..World::new()
    };
    let ana = world.person();
    let item = ana
        .save(MINE, ItemKind::Prompt, "First", &format!("Use {KEY}."))
        .card
        .item;
    // It is still the copy that came with the program: it has never been synchronized.
    let proposal = ProposeItem {
        item: item.clone(),
        to_library: "community".into(),
        message: String::new(),
        improve_original: false,
        allow: vec![],
    };
    let check = ana.ask(CheckProposal { proposal }).unwrap();
    let said: Vec<_> = check.blocked.iter().map(|b| b.item.as_ref()).collect();
    assert_eq!(said, [Some(&item)]);
}

#[test]
fn the_text_of_an_ai_is_said_before_proposing_it() {
    let p = proposing();
    open_to_ai(&p.bea, &[MINE], Some(MINE)).unwrap();
    let shelf = shelf_of(&p.bea);
    for title in ["Of an AI", "Another"] {
        let text = new(ItemKind::Prompt, title, "Of an AI.");
        shelf.create(text, "AI").unwrap();
    }
    p.bea.service.notice_changes();
    let item = crate::at(MINE, ItemKind::Prompt, "of-an-ai");
    let check = p.check(&item, "", vec![]);
    assert_eq!(check.blocked, []);
    let [said] = &check.to_look_at[..] else {
        panic!("only of that item: {check:?}");
    };
    assert_eq!(said.finding.code, "written_by_ai");
    assert_eq!(said.finding.values, [Lang::En.to_string()]);
    let allow = vec![said.allow_id.clone()];
    assert_eq!(p.check(&item, "", allow.clone()), SharingCheck::default());
    p.pulls(Reply::json(201, pull("open", "x")));
    p.propose_item(&item, "", allow).unwrap();
}

#[test]
fn an_honest_title_can_be_proposed() {
    let p = proposing();
    let title = "XAI: explicabilidad de modelos de inteligencia artificial";
    let item = origins::retitle(&p.bea, &p.item, title).card.item;
    assert_eq!(p.check(&item, "", vec![]), SharingCheck::default());
    p.pulls(Reply::json(201, pull("open", "x")));
    p.propose_item(&item, "", vec![]).unwrap();
}
