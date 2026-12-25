//! The data that travels between the interface and the program.

pub use library_core::checks::{CheckReport, Finding, Severity};
pub use library_core::diff::{DiffKind, DiffLine, DiffPiece};
use library_core::{ItemKind, ItemPath, Lang, Level, Meta, PermissionId};
use serde::{Deserialize, Serialize};

// ── The program ─────────────────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    /// `windows`, `macos` or `linux`.
    pub platform: String,
    pub data_dir: String,
    /// The language of the system, if the interface speaks it.
    pub system_language: Lang,
    pub keychain: bool,
    /// There is a public community library to update from and to propose to.
    pub community_online: bool,
    /// «Sign in with GitHub» with a code is available; if not, only with a token.
    pub sign_in_with_code: bool,
    /// This copy of the program can ask if there is a newer version.
    pub updates: bool,
    /// Where the system does not let a program have keys that work from any other (Wayland), the command that opens the
    /// quick window: the person gives it keys in the settings of the system.
    #[serde(default)]
    pub quick_command: Option<String>,
}

/// A newer version of the program.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub version: String,
    /// What it says that changed: text from outside.
    pub notes: String,
    /// The program cannot put it in place: the person downloads it from the page of the releases.
    #[serde(default)]
    pub by_hand: bool,
}

// ── Libraries ───────────────────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LibraryKind {
    /// «My library»: always exists and never leaves the computer.
    Personal,
    /// Only on this computer.
    Local,
    /// The one that comes with the program.
    Community,
    /// Shared with people or with everybody.
    Shared,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Private,
    Public,
}

/// What this person can do in a shared library.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// See, copy and propose.
    Read,
    /// Add and change.
    Write,
    /// Also invite and remove people, and decide on proposals.
    Admin,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteInfo {
    /// Web address, to open it in the browser or to send it to somebody.
    pub url: String,
    pub host: String,
    pub owner: String,
    pub repo: String,
    /// `None` when it cannot be known (a site other than GitHub, or not signed in).
    pub visibility: Option<Visibility>,
    pub role: Option<Role>,
    /// It belongs to an organization and everybody in it can see it, also who was not invited.
    pub whole_organization: bool,
}

impl RemoteInfo {
    /// Whose it is. At GitHub nobody can take the name of another; at other sites whoever has the site gives the names,
    /// so the site goes with it.
    pub fn whose(&self) -> String {
        match (self.host.as_str(), self.owner.as_str()) {
            ("github.com", owner) => owner.to_owned(),
            (host, "") => host.to_owned(),
            (host, owner) => format!("{host}/{owner}"),
        }
    }
}

/// Why the program stopped before synchronizing: nothing was brought or sent until the person answers. To say yes, the
/// same question goes back as it came: `which` tells the items that it is about, and means nothing else. Only if they are
/// not the same any more it is asked again: a yes is still good when just the numbers changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "why", rename_all = "snake_case")]
pub enum SyncQuestion {
    /// When it was shared, or joined, only some people could see it. Now anybody can.
    NowPublic,
    /// The same, but not for everybody: now the whole organization that it belongs to can see it.
    NowOrganization,
    /// It is no longer the library that was here: its history was started again, or there is another one in its place.
    /// `gone`: items of this computer that are not in it.
    StartedAgain {
        gone: u32,
        another_library: bool,
        which: String,
    },
    /// Many items would disappear: `here`, they are missing on this computer and would be removed for everybody;
    /// if not, others removed them and they would be removed here.
    ManyGone {
        items: u32,
        of: u32,
        here: bool,
        which: String,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum SyncState {
    /// Nothing to share: it only lives here.
    #[default]
    LocalOnly,
    UpToDate {
        at: Option<i64>,
    },
    /// Changes made here that have not been sent yet.
    Pending {
        changes: u32,
    },
    /// Also while a library is shared for the first time. Until that ends, its kind is still the one of before.
    Syncing,
    /// Somebody else changed the same items: the person has to choose.
    NeedsDecision {
        items: u32,
    },
    /// It stopped to ask, and it does not go on by itself.
    Asks {
        question: SyncQuestion,
    },
    /// With the field `folder`, it is the copy of this computer that cannot be opened, not the shared one.
    Failed {
        error: crate::ApiError,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub kind: LibraryKind,
    /// `#rrggbb`, to tell libraries apart at a glance.
    pub color: String,
    pub items: u32,
    pub can_edit: bool,
    pub remote: Option<RemoteInfo>,
    pub sync: SyncState,
    /// The person said that they trust it. Items of libraries that are not trusted open with a notice.
    pub trusted: bool,
    /// Items changed here that the others do not have, whatever `sync` says: a failure does not hide them. While it is
    /// being synchronized, the ones that there were when it began.
    #[serde(default)]
    pub unsent: u32,
    /// The shared one did not open the last time: it was deleted, or this person is not in it any more. What is here can
    /// be the only copy.
    #[serde(default)]
    pub shut: bool,
    /// Files of its folder that the program cannot use, so nobody else has them: without the folder they are lost.
    #[serde(default)]
    pub apart: u32,
}

impl LibraryInfo {
    /// Somebody else writes in it, and the person has not said that they trust them. One that is only here can also be
    /// not `trusted`: it came with a backup, or the program had lost it.
    pub fn is_of_strangers(&self) -> bool {
        self.kind == LibraryKind::Shared && !self.trusted
    }

    /// The name to show or to say. Anybody can call their library as one that the person has, but not take the name of
    /// its owner: of strangers, the owner goes first.
    pub fn said_name(&self) -> String {
        match &self.remote {
            Some(remote) if self.is_of_strangers() => {
                format!("{} / {}", remote.whose(), self.name)
            }
            _ => self.name.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryDraft {
    pub name: String,
    pub description: String,
    pub color: String,
}

// ── Items ───────────────────────────────────────────────────────────────────────────────────────────────

/// Which item: a library and a place inside it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemRef {
    pub library: String,
    #[serde(flatten)]
    pub path: ItemPath,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    /// With a search, the best match; without it, the title.
    #[default]
    Best,
    Title,
    Newest,
    MostUsed,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ItemsQuery {
    pub text: String,
    /// Empty lists mean «all».
    pub libraries: Vec<String>,
    pub kinds: Vec<ItemKind>,
    pub categories: Vec<String>,
    pub levels: Vec<Level>,
    pub tags: Vec<String>,
    pub country: Option<String>,
    /// Preferred language: each item appears once, in this language if it has it.
    pub lang: Option<Lang>,
    /// Leave out the items that do not have `lang`.
    pub only_lang: bool,
    pub favorites: bool,
    pub collection: Option<String>,
    pub sort: Sort,
    pub offset: u32,
    /// Up to 200; 0 means 60.
    pub limit: u32,
}

/// What a list shows of an item.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemCard {
    pub item: ItemRef,
    pub lang: Lang,
    /// Every language in which it exists.
    pub langs: Vec<Lang>,
    pub title: String,
    pub description: String,
    pub category: Option<String>,
    pub tags: Vec<String>,
    pub level: Option<Level>,
    pub author: Option<String>,
    pub country: Option<String>,
    pub ai_generated: bool,
    pub favorite: bool,
    /// Times it was copied on this computer.
    pub used: u32,
    /// Unix seconds.
    pub updated_at: i64,
    /// Blanks to fill in.
    pub variables: u32,
    /// How the text begins, to recognise it without opening it.
    #[serde(default)]
    pub preview: String,
    /// There is something to look at before using it (hidden letters, dangerous orders…).
    pub has_warnings: bool,
    /// An AI wrote the text of today, in this language, and the person has not said yet that it is fine.
    #[serde(default)]
    pub written_by_ai: bool,
    /// The line where the words of a search are, if they are only inside the text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub found_in: Option<String>,
}

/// How many letters of a text go in [`ItemCard::preview`].
pub const PREVIEW: usize = 280;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Facet {
    pub value: String,
    pub count: u32,
}

/// How many results each filter would leave.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Facets {
    pub libraries: Vec<Facet>,
    pub kinds: Vec<Facet>,
    pub categories: Vec<Facet>,
    pub levels: Vec<Facet>,
    pub tags: Vec<Facet>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ItemsPage {
    pub items: Vec<ItemCard>,
    pub total: u32,
    pub facets: Facets,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemDetail {
    pub card: ItemCard,
    pub meta: Meta,
    /// The Markdown as it was written: what the editor opens.
    pub body: String,
    /// What is copied: the prompt or the instructions, without the help below them.
    pub text: String,
    /// `text` and the help («How to use it», examples) as clean HTML: safe to put in the page.
    pub text_html: String,
    pub help_html: String,
    /// Blanks of `text`, in order.
    pub blanks: Vec<Blank>,
    pub fingerprint: String,
    pub version: u32,
    pub versions: u32,
    pub can_edit: bool,
    /// The item it is a version of (`meta.based_on`), if a library of this computer still has it.
    pub original: Option<ItemRef>,
    pub checks: CheckReport,
    /// Support files of a skill (`references/style.md`). What is found in them is in `checks`, with the name of the
    /// file as `field`.
    pub files: Vec<String>,
    /// An AI wrote the text of today and the person has not said yet that it is fine.
    pub written_by_ai: bool,
    /// It says that a person reviewed this text, and it is this one and not another one before it. Strangers can write that
    /// of their own text: it only counts where the person trusts who says it.
    #[serde(default)]
    pub reviewed: bool,
    /// Only in the kinds that can be installed.
    #[serde(default)]
    pub for_ais: Option<ForAis>,
    /// The folder where the item lives, for «Show in folder».
    pub folder: String,
}

/// What an AI program loads of an installed item in every conversation, also if nobody uses it: exactly what will be
/// written, to show it before.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForAis {
    /// In a skill it is when to use it, which is not the description of the card.
    pub description: String,
    /// What the skill says that it needs. It comes from the file of somebody else: the editor does not have it.
    pub compatibility: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blank {
    /// As it is written between the braces.
    pub name: String,
    /// As people read it: «client name».
    pub label: String,
    /// What the person wrote the last time (only on this computer).
    pub last: Option<String>,
}

/// A support file of a skill, exactly as an AI would read it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SupportText {
    pub file: String,
    /// `None`: it is not a text, so it was not checked and it is never given to an AI.
    pub text: Option<String>,
    /// It was longer than what is shown.
    pub cut: bool,
    pub findings: Vec<Finding>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemDraft {
    pub lang: Lang,
    pub meta: Meta,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveItem {
    pub library: String,
    /// `None` creates a new item; its place comes from the title.
    pub path: Option<ItemPath>,
    pub draft: ItemDraft,
    /// Fingerprint of what the person opened: if it changed meanwhile, nothing is saved. `None`: this text is new, so if
    /// the item already has one in that language, nothing is saved either.
    pub expected: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopyItem {
    pub from: ItemRef,
    pub to_library: String,
    /// «Make my version»: it remembers the original and its author, and forgets the review and the score.
    pub as_my_version: bool,
    /// Also remove it from where it was.
    pub remove_original: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeletedItem {
    pub item: ItemRef,
    pub title: String,
    pub deleted_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionInfo {
    /// 1 is the oldest.
    pub number: u32,
    /// Opaque identifier for the other orders.
    pub id: String,
    pub at: i64,
    /// Empty if they have not said their name.
    pub author: String,
    pub fingerprint: String,
    /// `created`, `edited`, `restored`, `imported`, `synced`, `outside` (edited with another program) or `ai`.
    pub reason: String,
}

// ── Collections ─────────────────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Collection {
    /// `<library>/<slug>`.
    pub id: String,
    pub library: String,
    pub name: String,
    pub description: String,
    pub items: Vec<ItemRef>,
    pub can_edit: bool,
    pub fingerprint: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionDraft {
    /// `None` creates a new one.
    pub id: Option<String>,
    pub library: String,
    pub name: String,
    pub description: String,
    pub items: Vec<ItemRef>,
    /// Fingerprint of what the person opened: if it changed meanwhile, nothing is saved.
    pub expected: Option<String>,
}

// ── In and out ──────────────────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    /// The file as it is in the library.
    Markdown,
    /// Only the text to paste, without the front matter.
    PlainText,
    /// Standard skill: a ZIP with `<name>/SKILL.md`.
    SkillZip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportFrom {
    /// The program asks for files (.md, .zip, a library that was exported).
    Files,
    Folder,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImportEntry {
    pub index: u32,
    pub source: String,
    pub draft: ItemDraft,
    pub checks: CheckReport,
    /// There is already one with the same text in the chosen library.
    pub already_have: bool,
}

/// What was found, before anything is saved.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImportPreview {
    pub id: String,
    pub from: String,
    /// License of the source, if it says one.
    pub license: Option<String>,
    pub entries: Vec<ImportEntry>,
    /// How many more there were in a source that is too big to be looked at whole.
    pub more: u32,
    /// Files that were left out.
    pub skipped: Vec<SkippedFile>,
}

/// Why a file is left out: what each one is, in the same order, a link to another file, a name that could write in
/// another place, not part of a library, too big, not a text, it cannot be read, a picture, a document, a table or a
/// program, more than the program takes at once (`path` is how many), a name that other systems take for the same as
/// another one, part of a library that is damaged, a collection, which is not brought, a file that is in the library but
/// could not be written in its folder, one that does not look like a text for an AI, or an empty one.
pub const SKIP_REASONS: &[&str] = &[
    "link",
    "unsafe_path",
    "not_known",
    "too_big",
    "not_text",
    "unreadable",
    "code_file",
    "too_many",
    "same_name",
    "damaged",
    "collection",
    "not_written",
    "not_used",
    "empty",
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkippedFile {
    pub path: String,
    /// One of [`SKIP_REASONS`].
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportChoice {
    pub preview: String,
    pub entries: Vec<u32>,
    pub library: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedFile {
    pub path: String,
    /// Of a library, what is in its folder and could not go in this file.
    #[serde(default)]
    pub left_out: u32,
}

/// Something that a backup could not keep or bring back.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftOut {
    /// The name of the library. Empty for what is of the program (the settings, the picture of the background) and for
    /// the line that says how many more there are (`too_many`).
    pub library: String,
    pub file: SkippedFile,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupSaved {
    pub path: String,
    pub libraries: u32,
    /// Files that are not in it, or that are in it as they are or with an earlier text because they could not be read.
    pub left_out: Vec<LeftOut>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupRestored {
    /// The libraries that got something, or that were made for it.
    pub libraries: Vec<LibraryInfo>,
    /// Items and collections that were missing here, also the ones that cannot be read.
    pub added: u32,
    /// Items that were here with another text: the one of the backup was put beside it.
    pub beside: u32,
    /// One of `libraries` was shared: here it is a copy that no longer receives what the others change.
    #[serde(default)]
    pub was_shared: bool,
    pub left_out: Vec<LeftOut>,
}

// ── AI programs ─────────────────────────────────────────────────────────────────────────────────────────

/// An AI program of this computer (Claude Desktop, Claude Code, Codex, Cursor…).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiTool {
    pub id: String,
    pub name: String,
    pub found: bool,
    /// The connector is in its settings, with the libraries of this folder.
    pub connected: bool,
    /// It is in its settings with the libraries of another folder: the program goes on reading those, whatever is closed
    /// here, until it is connected again or taken away.
    #[serde(default)]
    pub other_folder: Option<String>,
    /// The program can write the settings by itself; if not, the person pastes `snippet`.
    pub can_connect: bool,
    /// The file that would change, to show it before doing it.
    pub config_file: Option<String>,
    /// The folder with these settings as they were before the last changes, if there were any. They can hold keys.
    #[serde(default)]
    pub copies: Option<String>,
    /// The exact text or command that connects it, never cut.
    pub snippet: String,
    pub takes_skills: bool,
    pub takes_agents: bool,
    /// Where it looks for skills and for agents, to show it before writing there.
    pub skills_folder: Option<String>,
    pub agents_folder: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledItem {
    pub item: ItemRef,
    /// The language in which it was put there: updating keeps it.
    pub lang: Lang,
    pub title: String,
    pub tool: String,
    pub path: String,
    /// The library has a newer text than the installed one.
    pub outdated: bool,
    /// Somebody changed the installed file by hand: updating would lose it.
    pub changed_outside: bool,
    /// It is no longer in the library, and the AI program goes on using what was put there.
    #[serde(default)]
    pub gone: bool,
    /// The AI program already has something of its own with this name, so only one of the two is used.
    #[serde(default)]
    pub same_name: bool,
}

// ── Account and sharing ─────────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignInFor {
    /// Propose to public libraries.
    Community,
    /// Also private libraries and invitations.
    Teams,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub login: String,
    pub name: Option<String>,
    pub can: SignInFor,
    /// `false`: the system has no safe place, so the session ends when the program closes.
    pub remembered: bool,
    /// The session does not work any more: the person has to enter again. What is public can still be read.
    #[serde(default)]
    pub expired: bool,
}

impl Account {
    /// Whether what this needs can be asked for now.
    pub fn reaches(&self, purpose: SignInFor) -> bool {
        !self.expired && self.can >= purpose
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignInCode {
    /// The code that the person writes in the page of GitHub.
    pub code: String,
    /// Always `https://github.com/login/device`.
    pub page: String,
    pub expires_in: u32,
    pub poll_every: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum SignInProgress {
    Waiting,
    SlowDown { poll_every: u32 },
    Done { account: Account },
    Expired,
    Denied,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareLibrary {
    pub library: String,
    /// Name of the repository on GitHub.
    pub repo_name: String,
    /// `None`: the account of the person; if not, one of their organizations.
    pub organization: Option<String>,
    pub visibility: Visibility,
    /// Fingerprints of findings that the person marked as a mistake («it is an example»).
    pub allow: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Organization {
    pub login: String,
}

/// What to look at before sharing a library or proposing an item.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SharingCheck {
    /// Nothing is sent while these are there.
    pub blocked: Vec<Blocked>,
    /// What may be there on purpose. Personal data does not prevent anything and has no `allow_id`. What an AI wrote and
    /// nobody has looked at (`written_by_ai`) is not sent until the person says that it looks good, or its `allow_id` comes
    /// in `allow`.
    pub to_look_at: Vec<Blocked>,
}

/// Something that must not leave the computer, and where it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blocked {
    /// `None`: it is in the name, the description or a collection of the library, and `title` is the file.
    pub item: Option<ItemRef>,
    pub title: String,
    pub finding: Finding,
    /// To allow it on purpose. Of that exact key or text.
    pub allow_id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Choice {
    Mine,
    Theirs,
    /// Theirs stays in its place and mine is kept beside it with another name.
    Both,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    pub path: ItemPath,
    pub choice: Choice,
    /// `Conflict::seen` of what was shown. If the others changed it again meanwhile, it is asked again.
    pub seen: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Conflict {
    pub path: ItemPath,
    pub title: String,
    /// `None`: that side deleted it.
    pub mine: Option<ItemDraft>,
    pub theirs: Option<ItemDraft>,
    pub their_author: Option<String>,
    pub their_at: Option<i64>,
    pub diff: Vec<DiffLine>,
    /// Which text of theirs this is, to decide on this one and not on another.
    pub seen: String,
    /// Support files that are different on each side.
    pub files: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncReport {
    pub received: u32,
    pub sent: u32,
    /// It stopped to ask this, and did nothing else.
    pub question: Option<SyncQuestion>,
    /// The rest is already synchronized; these wait for a decision.
    pub conflicts: Vec<Conflict>,
    /// Nothing was sent because of these.
    pub blocked: Vec<Blocked>,
    /// Files of the shared library that were ignored because they are not safe or not part of the format.
    pub ignored: Vec<SkippedFile>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    pub login: String,
    pub name: Option<String>,
    pub role: Role,
    pub is_me: bool,
    pub is_owner: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invitation {
    pub id: u64,
    pub login: String,
    pub role: Role,
    pub sent_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct People {
    pub members: Vec<Member>,
    pub invitations: Vec<Invitation>,
    pub can_manage: bool,
    /// Only the libraries of an organization can have members who only read (a rule of GitHub).
    pub read_only_possible: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvitationForMe {
    pub id: u64,
    pub from: String,
    pub url: String,
    pub library_name: String,
    pub role: Role,
    pub private: bool,
}

// ── Proposals ───────────────────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalState {
    InReview,
    Accepted,
    Declined,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposal {
    pub library: String,
    pub number: u64,
    pub title: String,
    pub author: String,
    pub state: ProposalState,
    pub at: i64,
    pub url: String,
    pub mine: bool,
    /// Only in the answer to accepting it: it is accepted, but the words for its author could not be sent.
    #[serde(default)]
    pub words_lost: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposeItem {
    pub item: ItemRef,
    pub to_library: String,
    pub message: String,
    /// Replace the original it is based on, instead of adding a new item.
    pub improve_original: bool,
    pub allow: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProposedChange {
    pub path: ItemPath,
    pub lang: Lang,
    pub before: Option<ItemDraft>,
    pub after: Option<ItemDraft>,
    pub diff: Vec<DiffLine>,
    pub checks: CheckReport,
    /// Somebody changed it in the library after the proposal was sent. Accepting it joins the two changes, so what comes
    /// out is not exactly what is here.
    #[serde(default)]
    pub changed_since: bool,
}

/// A file that goes with a skill and that the proposal adds, changes or deletes. An AI obeys it as much as the text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProposedFile {
    /// The skill that it goes with. Its text can be among the changes or not.
    pub path: ItemPath,
    /// The title of that skill, in the language of the person if it has it.
    pub title: String,
    /// As the skill names it: `references/style.md`.
    pub file: String,
    pub before: Option<FileText>,
    pub after: Option<FileText>,
    /// Only if it was there and both are texts.
    pub diff: Vec<DiffLine>,
    /// What is found in it as it would be.
    pub findings: Vec<Finding>,
    /// The same as in [`ProposedChange`].
    #[serde(default)]
    pub changed_since: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileText {
    /// Every letter, never cut. `None`: it is not a text, so nobody can read it here.
    pub text: Option<String>,
    /// In bytes.
    pub size: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProposalDetail {
    pub proposal: Proposal,
    pub message: String,
    pub changes: Vec<ProposedChange>,
    /// The files that go with the skills, those of the same skill together.
    #[serde(default)]
    pub files: Vec<ProposedFile>,
    /// Files that are not of an item, or that this program does not take: accepting them needs a look in the browser.
    pub other_files: Vec<String>,
    /// Whether it can be joined with what the library has now. `None`: GitHub has not said it, or it is decided.
    #[serde(default)]
    pub fits: Option<bool>,
    pub can_decide: bool,
    /// The exact version that was reviewed, with what others had changed in the same files of the library until then. If
    /// one of the two is another now, the decision is refused.
    pub reviewed_id: String,
}

impl ProposalDetail {
    /// Everything that it brings can be read here. If not, accepting it answers `NotAllowed` with the field
    /// `other_files`.
    pub fn is_whole(&self) -> bool {
        let is_read = |f: &ProposedFile| f.after.as_ref().is_none_or(|a| a.text.is_some());
        self.other_files.is_empty() && self.files.iter().all(is_read)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecideProposal {
    pub library: String,
    pub number: u64,
    pub accept: bool,
    pub message: String,
    pub reviewed_id: String,
}

/// A declared permission, for lists that only need the identifiers.
pub type Permissions = Vec<PermissionId>;

// ── Notices from the program ────────────────────────────────────────────────────────────────────────────

/// What the program tells the interface without being asked (Tauri event `changed`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "what", rename_all = "snake_case")]
pub enum Changed {
    Settings,
    /// Items, collections or versions of a library.
    Library {
        id: String,
    },
    /// The list of libraries or the state of their synchronization.
    Libraries,
    Account,
}

/// Something that happened and that the person has to know, even if they were not looking.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub id: String,
    pub what: NoticeKind,
    /// The library it is about, by its id: two can have the same name. `None`: it is about none, or an earlier version
    /// of the program wrote it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library: Option<String>,
    /// Names, paths or numbers for the sentence.
    pub values: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoticeKind {
    /// The settings could not be read: they are the usual ones again, and «Work offline» is on to be safe.
    SettingsDamaged,
    /// The list of libraries could not be read. `values`: how many of its folders were found and put back.
    ListDamaged,
    /// Some versions of a library were damaged. Its texts of today are fine; versions of before can be missing, and
    /// something that was deleted just before can be here again. `values`: its name, and the folder inside the library
    /// where what was damaged is now, if anything was left of it.
    LibraryRepaired,
    /// A library cannot be opened. `values`: its name or its folder.
    LibraryClosed,
    /// Something emptied the folder of «My library», and there is a new one. `values`: its name.
    LibraryEmptied,
    /// A file changed with another program could not be joined and was left beside. `values`: library and file.
    FileKeptBeside,
    /// A text, or a collection, was changed with another program and cannot be understood now: the last one that could
    /// be is still used. `values`: its title and its file.
    NotUnderstood,
    /// The name or the description of a shared library changed, but in the page that people see there somebody wrote
    /// something by hand that still has the old one. `values`: its name and its address.
    PageNotChanged,
    /// The same with the description that GitHub shows: only who manages the library can change it. `values`: the same.
    DescriptionNotChanged,
    /// The session could not be erased from the place where the system keeps passwords.
    SessionNotErased,
    /// The keys of the quick window did not work when the program started: almost always, another program has them.
    /// `values`: the keys.
    QuickKeysDoNotWork,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whose_a_library_is_cannot_be_made_up() {
        let whose = |host: &str, owner: &str| {
            RemoteInfo {
                url: String::new(),
                host: host.into(),
                owner: owner.into(),
                repo: "x".into(),
                visibility: None,
                role: None,
                whole_organization: false,
            }
            .whose()
        };
        assert_eq!(whose("github.com", "acme"), "acme");
        assert_eq!(whose("git.example", "acme"), "git.example/acme");
        assert_eq!(whose("git.example", ""), "git.example");
    }
}
