use serde::Deserialize;

use crate::client::GitHub;
use crate::error::{ForgeError, Result, bad_answer};
use crate::http::{Answer, MAX_JSON};
use crate::names;
use crate::token::Purpose;

const MAX_ORGANIZATIONS: usize = 300;

/// Whose session this is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub login: String,
    pub id: u64,
    pub name: Option<String>,
}

impl Account {
    /// The address that signs the versions that are shared: GitHub knows whose it is, and the real one stays private.
    pub fn private_email(&self) -> String {
        format!("{}+{}@users.noreply.github.com", self.id, self.login)
    }

    pub(crate) fn from_answer(answer: &Answer) -> Result<Self> {
        #[derive(Deserialize)]
        struct User {
            login: String,
            id: u64,
            name: Option<String>,
        }
        let user: User = answer.json()?;
        if !names::is_login(&user.login) {
            return Err(bad_answer("the name of the account is not valid"));
        }
        // It ends up in the signature of each version, where a new line would start another field.
        let name = user.name.map(|n| {
            n.chars()
                .filter(|c| !c.is_control())
                .take(200)
                .collect::<String>()
                .trim()
                .to_owned()
        });
        Ok(Account {
            login: user.login,
            id: user.id,
            name: name.filter(|n| !n.is_empty()),
        })
    }
}

/// An organization where this person can create libraries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Organization {
    pub login: String,
}

impl GitHub {
    pub fn account(&self) -> Result<Account> {
        let token = self.token().cloned().ok_or(ForgeError::NotSignedIn)?;
        Ok(self.check_token(token)?.0)
    }

    /// The organizations where this person can create repositories. The ones that do not say it are left out, unless the
    /// person is one of their owners.
    pub fn organizations(&self) -> Result<Vec<Organization>> {
        #[derive(Deserialize)]
        struct Membership {
            state: String,
            role: String,
            organization: Org,
            permissions: Option<Permissions>,
        }
        #[derive(Deserialize)]
        struct Org {
            login: String,
        }
        #[derive(Deserialize)]
        struct Permissions {
            can_create_repository: bool,
        }
        self.need(Purpose::Teams)?;
        let list = self.list::<Membership>(
            "/user/memberships/orgs?state=active&per_page=100",
            MAX_ORGANIZATIONS,
            MAX_JSON,
        )?;
        let mut found: Vec<Organization> = list
            .items
            .into_iter()
            .filter(|m| {
                m.state == "active"
                    && (m.role == "admin"
                        || m.permissions
                            .as_ref()
                            .is_some_and(|p| p.can_create_repository))
            })
            .filter(|m| names::is_login(&m.organization.login))
            .map(|m| Organization {
                login: m.organization.login,
            })
            .collect();
        found.sort_by_key(|o| o.login.to_ascii_lowercase());
        Ok(found)
    }
}
