//! The client against a pretend GitHub on this computer.

mod account;
mod import;
mod people;
mod proposals;
mod repositories;
mod safe_out;
mod wire;

use library_forge::RepoName;
use library_forge::testing::{FakeGitHub, Reply};
use serde_json::{Value, json};

pub const TEAMS: &str = "repo, read:org";
pub const COMMUNITY: &str = "public_repo";

pub fn repo(name: &str) -> RepoName {
    name.parse().unwrap()
}

pub fn sha(digit: char) -> String {
    digit.to_string().repeat(40)
}

/// A repository as GitHub describes it, with more fields than the ones that are read.
pub fn repo_json(full_name: &str) -> Value {
    let (owner, name) = full_name.split_once('/').unwrap();
    json!({
        "id": 1296269, "node_id": "MDEwOlJlcG9zaXRvcnkxMjk2MjY5", "name": name, "full_name": full_name,
        "owner": { "login": owner, "id": 1, "type": "User", "site_admin": false },
        "private": false, "visibility": "public", "description": "Prompts of the team", "fork": false,
        "size": 108, "default_branch": "main", "archived": false, "disabled": false,
        "permissions": { "admin": true, "maintain": true, "push": true, "triage": true, "pull": true },
        "license": { "key": "mit", "name": "MIT License", "spdx_id": "MIT" },
        "temp_clone_token": "ABTLWHOULUVAXGTRYU7OC2876QJ2O",
    })
}

/// Changes some fields of an answer.
pub fn with(mut base: Value, changes: Value) -> Value {
    for (key, value) in changes.as_object().unwrap() {
        base[key] = value.clone();
    }
    base
}

pub fn user_json(login: &str) -> Value {
    json!({ "login": login, "id": 583231, "name": "Ana López", "type": "User", "email": "ana@private.example" })
}

/// Who the session belongs to.
pub fn as_user(fake: &FakeGitHub, login: &str, scopes: &str) {
    fake.on(
        "GET /api/user",
        Reply::json(200, user_json(login)).header("x-oauth-scopes", scopes),
    );
}
