//! What an item is: the front matter of its file and the text below it.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::skill::{one_line, shorten};

/// Declares an enum whose variants are written as fixed words in files, messages and paths.
macro_rules! words {
    ($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $variant:ident = $word:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub enum $name { $($(#[$vdoc])* #[serde(rename = $word)] $variant),+ }

        impl $name {
            /// Every value, in the order in which people see them.
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub const fn as_str(self) -> &'static str {
                match self { $($name::$variant => $word),+ }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(self.as_str()) }
        }

        impl FromStr for $name {
            type Err = UnknownWord;
            fn from_str(s: &str) -> Result<Self, UnknownWord> {
                match s { $($word => Ok($name::$variant),)+ _ => Err(UnknownWord(s.to_owned())) }
            }
        }
    };
}

/// A word that is not one of the allowed values.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown value «{0}»")]
pub struct UnknownWord(pub String);

words! {
    /// The kinds of item. Plugins and flows are only a description and a link: their code is never stored.
    ItemKind {
        Prompt = "prompt",
        /// Instructions that an AI loads when it needs them, in the standard `SKILL.md` format.
        Skill = "skill",
        /// An assistant: the instructions that give an AI a role.
        Agent = "agent",
        /// A recipe with fixed steps for a person.
        Process = "process",
        Guide = "guide",
        /// An extension for an AI program, hosted somewhere else.
        Plugin = "plugin",
        /// An automation (n8n, Make, Zapier…) explained step by step and hosted somewhere else.
        Flow = "flow",
    }
}

impl ItemKind {
    /// The folder of a library where items of this kind live.
    pub const fn folder(self) -> &'static str {
        match self {
            ItemKind::Prompt => "prompts",
            ItemKind::Skill => "skills",
            ItemKind::Agent => "agents",
            ItemKind::Process => "processes",
            ItemKind::Guide => "guides",
            ItemKind::Plugin => "plugins",
            ItemKind::Flow => "flows",
        }
    }

    pub fn from_folder(folder: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.folder() == folder)
    }

    /// Items that act for a person declare what they can do; the rest are only text to read or paste.
    pub const fn declares_permissions(self) -> bool {
        matches!(
            self,
            ItemKind::Skill | ItemKind::Agent | ItemKind::Plugin | ItemKind::Flow
        )
    }

    /// Items that live somewhere else and need a link.
    pub const fn needs_link(self) -> bool {
        matches!(self, ItemKind::Plugin)
    }
}

words! {
    Level { Beginner = "beginner", Intermediate = "intermediate", Advanced = "advanced" }
}

words! {
    /// The languages an item can be written in (BCP 47 codes). The interface speaks the same four.
    Lang { En = "en", Es = "es", PtBr = "pt-BR", Ja = "ja" }
}

impl Lang {
    /// Reads a code whatever its capitals: `PT-br` is Brazilian Portuguese, and so are `pt` and `pt-PT`.
    pub fn parse_loose(s: &str) -> Option<Self> {
        let s = s.trim().to_ascii_lowercase().replace('_', "-");
        match s.split('-').next()? {
            "en" => Some(Lang::En),
            "es" => Some(Lang::Es),
            "pt" => Some(Lang::PtBr),
            "ja" => Some(Lang::Ja),
            _ => None,
        }
    }
}

words! {
    /// The licenses accepted by the community library. In a private library the license is optional.
    License { CcBy4 = "CC-BY-4.0", Cc0 = "CC0-1.0", Mit = "MIT", Apache2 = "Apache-2.0" }
}

words! {
    /// What an item says it needs, in plain words, before somebody uses it. It is a declaration, not a cage.
    PermissionId {
        ReadFiles = "read_files",
        ChangeFiles = "change_files",
        Internet = "internet",
        RunPrograms = "run_programs",
        ReadAccounts = "read_accounts",
        ActForYou = "act_for_you",
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Permission {
    pub id: PermissionId,
    /// Why it needs it, written by the author (up to 160 characters).
    pub purpose: String,
    /// Only for `internet`: the sites it visits (`example.com`, `*.example.com`; up to 10).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sites: Vec<String>,
}

/// The original this text was translated from, and the short hash of the original when it was translated.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslatedFrom {
    pub lang: Lang,
    pub hash: String,
}

/// Where «my version» comes from, so that the author of the original always gets credit.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BasedOn {
    pub title: String,
    pub author: String,
    /// Identifier of the library it was copied from and its place inside it (`prompts/meeting-minutes`).
    pub library: String,
    pub path: String,
    /// Fingerprint of the exact text that was copied.
    pub fingerprint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// The front matter of an item. Only `type` and `title` are needed to keep something for yourself; what the community
/// library asks for is checked apart (see `validate`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Meta {
    /// Only in skills: the name of the folder, as the standard asks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Only in `SKILL.md`, whose name does not say the language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<Lang>,
    #[serde(rename = "type")]
    pub kind: ItemKind,
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Only in skills: when the AI should use it (the `description` of the standard format).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<Level>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<License>,
    /// What its author wrote about its license, when it is none of the ones of [`License`]. It is there so that nobody
    /// gives the text another one without knowing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_license: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub ai_generated: bool,
    /// ISO 3166 code; for legal, tax and employment items, which change from country to country.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Address the item was imported from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// Plugins and flows: where the real thing lives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// `None` means that the author has not said; an empty list means that it needs nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<Permission>>,
    /// The blanks of the text, in the order in which they are asked. Blanks missing here are found in the text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variables: Vec<String>,
    /// How somebody would look for it, in their own words.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub searches: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tested_with: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tested_on: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tested_hash: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub reviewed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translated_from: Option<TranslatedFrom>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub based_on: Option<BasedOn>,
    /// Fields written by a newer version of the program: they are kept as they are.
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl Meta {
    pub fn new(kind: ItemKind, title: impl Into<String>) -> Self {
        Meta {
            name: None,
            lang: None,
            kind,
            title: title.into(),
            description: String::new(),
            trigger: None,
            category: None,
            tags: Vec::new(),
            level: None,
            license: None,
            other_license: None,
            author: None,
            ai_generated: false,
            country: None,
            origin: None,
            link: None,
            permissions: None,
            variables: Vec::new(),
            searches: Vec::new(),
            score: None,
            tested_with: Vec::new(),
            tested_on: None,
            tested_hash: None,
            reviewed: false,
            reviewed_hash: None,
            translated_from: None,
            based_on: None,
            extra: BTreeMap::new(),
        }
    }

    /// The license that the text says, whatever it is. If somebody wrote two, the one that others may not know counts.
    pub fn said_license(&self) -> Option<String> {
        let other = self.other_license.as_deref().map(str::trim);
        match other.filter(|l| !l.is_empty()) {
            Some(other) => Some(other.to_owned()),
            None => self.license.map(|l| l.to_string()),
        }
    }

    /// Leaves this one as the only one: in its place if it is of the library, or as it is written.
    pub fn say_license(&mut self, said: Option<&str>) {
        let said = said.map(str::trim).filter(|l| !l.is_empty());
        self.license = said.and_then(License::known);
        self.other_license = said
            .filter(|_| self.license.is_none())
            .map(|l| shorten(&one_line(l), MAX_OTHER_LICENSE));
    }
}

/// The most letters of a license that the library does not know. It is a name or a sentence, not the whole text.
const MAX_OTHER_LICENSE: usize = 200;

impl License {
    /// Reads a name as people write it: `MIT License`, `Apache License, Version 2.0`.
    pub fn known(name: &str) -> Option<License> {
        let squeezed: String = name
            .chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect();
        match squeezed.as_str() {
            "mit" | "mitlicense" => Some(License::Mit),
            "apache20" | "apachelicense20" | "apachelicenseversion20" => Some(License::Apache2),
            "ccby40" => Some(License::CcBy4),
            "cc0" | "cc010" => Some(License::Cc0),
            _ => None,
        }
    }
}

/// One file of a library: an item in one language.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemText {
    pub lang: Lang,
    pub meta: Meta,
    /// The Markdown below the front matter, with Unix line endings and no blank lines around it.
    pub body: String,
}

/// The place of an item inside a library: `prompts/meeting-minutes`, `skills/write-in-your-voice`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ItemPath {
    pub kind: ItemKind,
    pub slug: String,
}

impl fmt::Display for ItemPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.kind.folder(), self.slug)
    }
}
