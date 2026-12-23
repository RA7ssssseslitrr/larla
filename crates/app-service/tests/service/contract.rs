//! What the interface has to know is in one list.

use std::fs;
use std::path::Path;

use app_shared::{ApiError, ErrorCode, TOLD_APART};

/// Every failure of every test passes through here.
pub fn has_its_sentence(e: &ApiError) {
    if let Some(field) = &e.field {
        let is_known = TOLD_APART.contains(&(e.code, field.as_str()));
        assert!(
            is_known || e.code == ErrorCode::Invalid,
            "write it in TOLD_APART: {e:?}"
        );
    }
}

/// Also the ones that no test provokes.
#[test]
fn every_field_that_tells_a_failure_apart_is_in_the_list() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut seen = 0;
    for file in fs::read_dir(folder).unwrap() {
        let text = fs::read_to_string(file.unwrap().path()).unwrap();
        for piece in text.split(".field(\"").skip(1) {
            let field = piece.split('"').next().unwrap();
            let is_known = TOLD_APART.iter().any(|(_, f)| *f == field);
            assert!(
                // The first two come with `Invalid`; the last one, with any code: see `SyncState::Failed`.
                is_known || ["role", "picture", "folder"].contains(&field),
                "write it in TOLD_APART: {field}"
            );
            seen += 1;
        }
    }
    assert!(seen > 20, "{seen}");
}
