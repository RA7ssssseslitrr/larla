//! What a person has chosen for a library that has not been shared yet, and the short name that it will have.

use std::cell::RefCell;
use std::collections::HashMap;

use app_shared::Visibility;

/// The longest name that GitHub gives to one of these.
const LONGEST: usize = 100;

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub visibility: Visibility,
    pub organization: Option<String>,
    pub short_name: String,
    /// What can go as it is (`allow_id`).
    pub allowed: Vec<String>,
}

impl Plan {
    /// Whoever opens the window without looking shares with nobody who was not invited.
    pub fn new(name: &str) -> Plan {
        Plan {
            visibility: Visibility::Private,
            organization: None,
            short_name: propose_name(name),
            allowed: Vec::new(),
        }
    }
}

thread_local! {
    static PLANS: RefCell<HashMap<String, Plan>> = RefCell::new(HashMap::new());
}

pub fn of(library: &str) -> Option<Plan> {
    PLANS.with_borrow(|plans| plans.get(library).cloned())
}

pub fn keep(library: String, plan: Plan) {
    PLANS.with_borrow_mut(|plans| plans.insert(library, plan));
}

/// It is shared, or the person gave it up: the next time, if there is one, begins again.
pub fn forget(library: &str) {
    PLANS.with_borrow_mut(|plans| plans.remove(library));
}

/// A short name for the address, from the one people read. What has no Latin letters gets a common word.
fn propose_name(name: &str) -> String {
    let slug = library_core::place::slug_from(name);
    // `item-3f9a2c` says nothing to anybody.
    match slug.strip_prefix("item-") {
        Some(code) if code.len() == 6 && code.bytes().all(|b| b.is_ascii_hexdigit()) => {
            format!("library-{code}")
        }
        _ => slug,
    }
}

/// What can be part of an address: the rest becomes a hyphen while it is written.
pub fn tidy_name(written: &str) -> String {
    let mut out = String::new();
    for c in written.trim().chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let end = out.trim_matches(['-', '.']);
    end.chars().take(LONGEST).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_short_name_is_proposed_and_always_fits_in_an_address() {
        assert_eq!(
            propose_name("Ventas · Panadería Sol"),
            "ventas-panaderia-sol"
        );
        assert!(propose_name("営業部").starts_with("library-"));
        assert_eq!(propose_name("item-1"), "item-1");
        assert_eq!(tidy_name(" Mis textos! "), "Mis-textos");
        assert_eq!(tidy_name("..a__b--"), "a__b");
        assert_eq!(tidy_name("¿?"), "");
        assert_eq!(tidy_name(&"a".repeat(300)).len(), LONGEST);
    }

    #[test]
    fn a_plan_is_there_until_the_library_is_shared() {
        let plan = Plan {
            visibility: Visibility::Public,
            allowed: vec!["a".into()],
            ..Plan::new("Recetas")
        };
        keep("x".into(), plan.clone());
        assert_eq!(of("x"), Some(plan.clone()));
        assert_eq!(of("x"), Some(plan), "looking does not forget it");
        forget("x");
        assert_eq!(of("x"), None);
        assert_eq!(Plan::new("Recetas").visibility, Visibility::Private);
    }
}
