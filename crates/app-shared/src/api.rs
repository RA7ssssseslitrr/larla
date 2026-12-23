//! The closed list of orders. Each line of `orders!` creates the order, its name and its place in the [`Api`] trait, so
//! the program cannot forget one and the interface cannot ask for something that does not exist.

use library_core::{ItemKind, ItemPath};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::*;

/// An order that the interface can give, with the type of its answer.
pub trait Order: Serialize + DeserializeOwned {
    type Answer: Serialize + DeserializeOwned;
    const NAME: &'static str;
    /// The quick window can also give it: it only reads, copies, marks what is used or favorite, or closes.
    const QUICK: bool;
}

macro_rules! orders {
    ($( $(#[$doc:meta])* $flag:ident $name:ident as $ty:ident { $($(#[$fdoc:meta])* $field:ident : $fty:ty),* $(,)? } -> $answer:ty; )+) => {
        $(
            $(#[$doc])*
            #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
            pub struct $ty { $($(#[$fdoc])* pub $field: $fty),* }

            impl Order for $ty {
                type Answer = $answer;
                const NAME: &'static str = stringify!($name);
                const QUICK: bool = orders!(@quick $flag);
            }
        )+

        /// What the program knows how to do. One method per order.
        pub trait Api {
            $( $(#[$doc])* fn $name(&self, order: $ty) -> ApiResult<$answer>; )+
        }

        /// The names of every order, and whether the quick window can give it.
        pub const ORDERS: &[(&str, bool)] = &[$((stringify!($name), orders!(@quick $flag))),+];

        /// Reads an order by its name, does it and writes the answer.
        pub fn dispatch<A: Api + ?Sized>(api: &A, name: &str, data: Value) -> ApiResult<Value> {
            match name {
                $(
                    stringify!($name) => {
                        let order: $ty = serde_json::from_value(data)
                            .map_err(|e| ApiError::new(ErrorCode::BadRequest).detail(e.to_string()))?;
                        serde_json::to_value(api.$name(order)?)
                            .map_err(|e| ApiError::new(ErrorCode::Internal).detail(e.to_string()))
                    }
                )+
                _ => Err(ApiError::new(ErrorCode::BadRequest).detail("unknown order")),
            }
        }
    };
    (@quick quick) => { true };
    (@quick main) => { false };
}

orders! {
    // ── The program ──
    quick app_info as AppInfoOrder {} -> AppInfo;
    quick get_settings as GetSettings {} -> Settings;
    /// Checks and saves; returns what was saved.
    main save_settings as SaveSettings { settings: Settings } -> Settings;
    /// Tries again the keys of the quick window, which did not work when the program started: the other program can be
    /// closed now. It fails as `save_settings` does with keys that do not work.
    main try_quick_keys as TryQuickKeys {} -> ();
    /// Opens an address in the browser of the person. Only `https`, `http` and `mailto`.
    main open_link as OpenLink { url: String } -> ();
    quick copy_text as CopyText { text: String } -> ();
    /// Opens the main window, from the quick one, at an item if there is one.
    quick show_main as ShowMain { item: Option<ItemRef> } -> ();
    quick close_quick as CloseQuick {} -> ();
    /// What happened and has to be known. Each one stays until it is dismissed.
    main list_notices as ListNotices {} -> Vec<Notice>;
    main dismiss_notice as DismissNotice { id: String } -> ();
    /// Asks for a picture, keeps a reduced copy and returns it as a `data:` address. `None`: the person cancelled.
    main pick_background as PickBackground {} -> Option<String>;
    quick get_background as GetBackground {} -> Option<String>;
    /// Saves a theme as a file that can be shared. `None`: cancelled.
    main export_theme as ExportTheme { theme: Theme } -> Option<SavedFile>;
    main import_theme as ImportTheme {} -> Option<Theme>;
    /// Asks whether there is a newer version. Only if `AppInfo.updates`.
    main check_update as CheckUpdate {} -> Option<UpdateInfo>;
    /// Brings the version that `check_update` found, checks who signed it and starts it: the program closes. Not if it is
    /// `UpdateInfo.by_hand`.
    main install_update as InstallUpdate {} -> ();

    // ── Libraries ──
    quick list_libraries as ListLibraries {} -> Vec<LibraryInfo>;
    main create_library as CreateLibrary { draft: LibraryDraft } -> LibraryInfo;
    main update_library as UpdateLibrary { library: String, draft: LibraryDraft } -> LibraryInfo;
    /// Removes the copy of this computer (to the trash of the system when there is one). «My library» cannot be removed.
    main remove_library as RemoveLibrary { library: String } -> ();
    main trust_library as TrustLibrary { library: String, trusted: bool } -> LibraryInfo;
    main show_in_folder as ShowInFolder { library: String, item: Option<ItemPath> } -> ();
    /// The files of its folder in this computer that the program cannot use, and why. Not what stays in the shared one:
    /// that is `SyncReport.ignored`.
    main library_problems as LibraryProblems { library: String } -> Vec<SkippedFile>;

    // ── Items ──
    quick list_items as ListItems { query: ItemsQuery } -> ItemsPage;
    quick get_item as GetItem { item: ItemRef, lang: Option<library_core::Lang> } -> ItemDetail;
    /// A support file of a skill, to read it before trusting it.
    main read_support_file as ReadSupportFile { item: ItemRef, file: String } -> SupportText;
    /// The person read what an AI wrote and it is fine: it is theirs from now on.
    main looks_good as LooksGood { item: ItemRef, fingerprint: String } -> ItemDetail;
    /// The checks of a draft, while it is being written.
    main check_item as CheckItem { draft: ItemDraft } -> CheckReport;
    /// Markdown to clean HTML, for the preview of the editor.
    main preview as Preview { markdown: String } -> String;
    main save_item as SaveItemOrder { save: SaveItem } -> ItemDetail;
    main delete_item as DeleteItem { item: ItemRef } -> ();
    main list_deleted as ListDeleted { library: String } -> Vec<DeletedItem>;
    main restore_deleted as RestoreDeleted { item: ItemRef } -> ItemDetail;
    main copy_item as CopyItemOrder { copy: CopyItem } -> ItemDetail;
    main list_versions as ListVersions { item: ItemRef, lang: Option<library_core::Lang> } -> Vec<VersionInfo>;
    main get_version as GetVersion { item: ItemRef, lang: Option<library_core::Lang>, version: String } -> ItemDetail;
    /// From one version to another; `None` is the text of today.
    main compare as Compare { item: ItemRef, lang: Option<library_core::Lang>, from: String, to: Option<String> } -> Vec<DiffLine>;
    main restore_version as RestoreVersion { item: ItemRef, lang: Option<library_core::Lang>, version: String } -> ItemDetail;
    quick set_favorite as SetFavorite { item: ItemRef, favorite: bool } -> ();
    /// Counts a use and remembers what was written in the blanks, if the settings allow it.
    quick mark_used as MarkUsed { item: ItemRef, blanks: Vec<(String, String)> } -> ();
    /// Forgets recents, uses and what was written in blanks.
    main forget_activity as ForgetActivity {} -> ();
    quick recent_items as RecentItems { limit: u32 } -> Vec<ItemCard>;

    // ── Collections ──
    quick list_collections as ListCollections {} -> Vec<Collection>;
    main save_collection as SaveCollection { draft: CollectionDraft } -> Collection;
    /// `expected`: the fingerprint of what the person saw. If it changed meanwhile, nothing is deleted.
    main delete_collection as DeleteCollection { id: String, expected: Option<String> } -> ();

    // ── In and out ──
    main export_item as ExportItem { item: ItemRef, lang: Option<library_core::Lang>, format: ExportFormat } -> Option<SavedFile>;
    /// The whole library as a file, to give it to somebody by hand.
    main export_library as ExportLibrary { library: String } -> Option<SavedFile>;
    main import_preview as ImportPreviewOrder { from: ImportFrom, library: String } -> Option<ImportPreview>;
    /// From a public repository or a file of GitHub.
    main import_from_url as ImportFromUrl { url: String, library: String } -> ImportPreview;
    main import_confirm as ImportConfirm { choice: ImportChoice } -> Vec<ItemRef>;
    /// Every library and setting in one file, encrypted with a password.
    main backup_save as BackupSave { password: String } -> Option<BackupSaved>;
    /// Adds what the copy has; never deletes what is on the computer and never puts it in a library that is shared.
    main backup_restore as BackupRestore { password: String } -> Option<BackupRestored>;

    // ── AI programs ──
    main list_ai_tools as ListAiTools {} -> Vec<AiTool>;
    /// Writes the connector in the settings of the AI program, after keeping a copy of the file.
    main connect_ai_tool as ConnectAiTool { tool: String, connect: bool } -> AiTool;
    /// Opens the folder of `AiTool.copies`. The page only says of which program: the folder is one that the program knows.
    main show_settings_copies as ShowSettingsCopies { tool: String } -> ();
    /// `expected` is the fingerprint of the text that the person read: if it is another one now, nothing is installed.
    main install_item as InstallItem { item: ItemRef, lang: Option<library_core::Lang>, tool: String, replace_changes: bool, expected: Option<String> } -> InstalledItem;
    main uninstall_item as UninstallItem { item: ItemRef, tool: String } -> ();
    main list_installed as ListInstalled {} -> Vec<InstalledItem>;

    // ── Account ──
    main get_account as GetAccount {} -> Option<Account>;
    main sign_in_start as SignInStart { purpose: SignInFor } -> SignInCode;
    main sign_in_poll as SignInPoll {} -> SignInProgress;
    main sign_in_with_token as SignInWithToken { token: String } -> Account;
    main sign_out as SignOut {} -> ();

    // ── Sharing ──
    main list_organizations as ListOrganizations {} -> Vec<Organization>;
    /// What would block sharing, before trying.
    main check_sharing as CheckSharing { library: String } -> SharingCheck;
    main share_library as ShareLibraryOrder { share: ShareLibrary } -> LibraryInfo;
    /// Turns it back into a library of this computer only. The one on GitHub is not touched. Also for a library whose first
    /// sharing was cut ([`SyncState::Failed`] with the field `left_behind`): the program stops looking for it there.
    main stop_sharing as StopSharing { library: String } -> LibraryInfo;
    /// A site that is not one of [`KNOWN_SITES`] answers `NotAllowed` with the field `site`, until the person says that
    /// they know who runs it.
    main join_library as JoinLibrary { url: String, site_is_known: bool } -> LibraryInfo;
    /// `accept`: the question to which the person said yes, exactly as it was asked. If it is another one now, it is
    /// asked again. In a library whose first sharing was cut, it looks again whether that arrived.
    main sync_library as SyncLibrary { library: String, decisions: Vec<Decision>, allow: Vec<String>, accept: Option<SyncQuestion> } -> SyncReport;
    main list_people as ListPeople { library: String } -> People;
    main invite as Invite { library: String, login: String, role: Role } -> People;
    main change_role as ChangeRole { library: String, login: String, role: Role } -> People;
    main remove_person as RemovePerson { library: String, login: String } -> People;
    main cancel_invitation as CancelInvitation { library: String, id: u64 } -> People;
    main my_invitations as MyInvitations {} -> Vec<InvitationForMe>;
    /// Accepting also brings the library.
    main answer_invitation as AnswerInvitation { id: u64, accept: bool } -> Option<LibraryInfo>;

    // ── Proposals ──
    /// What would stop this proposal, and what is worth looking at in it, before trying. It sends nothing.
    main check_proposal as CheckProposal { proposal: ProposeItem } -> SharingCheck;
    main propose as Propose { proposal: ProposeItem } -> Proposal;
    main list_proposals as ListProposals { library: String } -> Vec<Proposal>;
    main get_proposal as GetProposal { library: String, number: u64 } -> ProposalDetail;
    main decide_proposal as DecideProposalOrder { decision: DecideProposal } -> Proposal;
}

/// Sites that many people use and somebody looks after. The program talks to others only if the person insists.
pub const KNOWN_SITES: &[&str] = &["github.com", "gitlab.com", "codeberg.org", "bitbucket.org"];

/// Kinds in the order in which the interface shows them, without those the person hid.
pub fn visible_kinds(settings: &Settings) -> Vec<ItemKind> {
    ItemKind::ALL
        .iter()
        .copied()
        .filter(|k| !settings.layout.hidden_kinds.contains(k))
        .collect()
}
