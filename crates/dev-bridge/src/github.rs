//! What the pretend GitHub needs to be useful from a browser: an account, a repository and the answers of a test.

use std::collections::BTreeMap;
use std::path::PathBuf;

use app_service::Sites;
use app_shared::{ApiError, ApiResult, ErrorCode};
use library_forge::testing::{FakeGitHub, Reply};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const ACCOUNT: &str = "acme";
pub const REPOSITORY: &str = "acme/team";

#[derive(Debug, Deserialize)]
pub struct Prepared {
    /// `GET /api/user`.
    line: String,
    status: u16,
    #[serde(default)]
    json: Value,
    #[serde(default)]
    headers: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub struct NewRepository {
    /// `acme/team`.
    name: String,
    #[serde(default)]
    private: bool,
}

#[derive(Debug, Serialize)]
pub struct Asked {
    line: String,
    body: Value,
}

pub struct Site {
    github: FakeGitHub,
    /// The libraries of its repositories: `<folder>/<owner>/<name>`.
    folder: PathBuf,
}

fn bad(why: impl std::fmt::Display) -> ApiError {
    ApiError::new(ErrorCode::BadRequest).detail(why.to_string())
}

impl Site {
    /// One where the account `acme` can enter with the token of the tests and has an empty repository.
    pub fn open(folder: PathBuf) -> ApiResult<Site> {
        let site = Site {
            github: FakeGitHub::start(),
            folder,
        };
        let user = json!({ "login": ACCOUNT, "id": 583_231, "name": "Acme", "type": "User", "email": null });
        site.answer(
            "GET /api/user",
            Reply::json(200, user).header("x-oauth-scopes", "repo, read:org"),
        );
        for empty in [
            "GET /api/user/memberships/orgs?state=active&per_page=100",
            "GET /api/user/repository_invitations?per_page=100",
        ] {
            site.answer(empty, Reply::json(200, json!([])));
        }
        site.repository(&NewRepository {
            name: REPOSITORY.into(),
            private: true,
        })?;
        Ok(site)
    }

    pub fn sites(&self) -> Sites {
        Sites::for_tests(self.github.client(), &self.folder)
    }

    fn answer(&self, line: &str, reply: Reply) {
        self.github.forget(line).on(line, reply);
    }

    pub fn prepare(&self, p: Prepared) {
        let reply = p
            .headers
            .iter()
            .fold(Reply::json(p.status, p.json), |r, (name, value)| {
                r.header(name, value)
            });
        self.answer(&p.line, reply);
    }

    /// Creates an empty repository, and answers as GitHub does when it is created and when it is looked at.
    pub fn repository(&self, new: &NewRepository) -> ApiResult<()> {
        let plain =
            |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        let parts = new
            .name
            .split_once('/')
            .filter(|(owner, name)| plain(owner) && plain(name));
        let (owner, name) = parts.ok_or_else(|| bad("the name is like acme/team"))?;
        let there = git2::Repository::init_bare(self.folder.join(owner).join(name)).map_err(bad)?;
        there.set_head("refs/heads/main").map_err(bad)?;
        let page = json!({
            "id": 1, "name": name, "full_name": new.name, "owner": { "login": owner, "id": 1, "type": "User" },
            "private": new.private, "visibility": if new.private { "private" } else { "public" }, "description": "",
            "fork": false, "size": 10, "default_branch": "main", "archived": false, "license": null,
            "permissions": { "admin": true, "maintain": true, "push": true, "triage": true, "pull": true },
        });
        self.answer("POST /api/user/repos", Reply::json(201, page.clone()));
        self.answer(
            &format!("GET /api/repos/{}", new.name),
            Reply::json(200, page),
        );
        let admin =
            json!({ "admin": true, "maintain": true, "push": true, "triage": true, "pull": true });
        for (list, answer) in [
            (
                "collaborators?per_page=100",
                json!([{ "login": owner, "id": 1, "role_name": "admin", "permissions": admin }]),
            ),
            ("invitations?per_page=100", json!([])),
            (
                "pulls?state=open&sort=created&direction=desc&per_page=50",
                json!([]),
            ),
            (
                "pulls?state=closed&sort=updated&direction=desc&per_page=30",
                json!([]),
            ),
        ] {
            self.answer(
                &format!("GET /api/repos/{}/{list}", new.name),
                Reply::json(200, answer),
            );
        }
        Ok(())
    }

    pub fn asked(&self) -> Vec<Asked> {
        self.github
            .seen()
            .iter()
            .map(|s| Asked {
                line: s.line(),
                body: s.json(),
            })
            .collect()
    }
}
