//! What the program does with each order. It knows nothing about windows: the desktop shell gives it a [`System`], the
//! tests another one, and the connector for AIs a third.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![cfg_attr(not(test), deny(clippy::panic, clippy::unreachable))]

mod account;
mod ai_tools;
mod backup;
mod by_ai;
mod catalog;
mod collections;
mod community;
mod connector;
mod contents;
mod door;
mod error;
mod given;
mod home;
mod installing;
mod items;
mod keychain;
mod leaving;
mod left_behind;
mod libraries;
mod look;
mod notices;
mod open_shelf;
mod origins;
mod other_settings;
mod pack;
mod page;
mod people;
mod propose;
mod ready;
mod records;
mod restore;
mod sharing;
mod start;
mod state;
mod support;
mod syncing;
mod system;
mod transfer;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use app_shared::*;
use library_core::{ItemPath, Lang};
use library_store::{Library, Writer};

pub use account::Sites;
pub use connector::{connector, serve_connector};
pub use keychain::{Keychain, MemoryKeychain, SystemKeychain};
pub use other_settings::CONNECTOR_ARGUMENT;
pub use system::{FileKind, System};

use catalog::Catalog;
use error::fail;
use home::{Home, Understood};
use state::{ACTIVITY, Activity, INSTALLED, LIBRARIES, NOTICES, Record, SETTINGS};

/// Everything the program can do.
pub struct Service {
    home: Home,
    system: Arc<dyn System>,
    keychain: Arc<dyn Keychain>,
    sites: Sites,
    settings: Mutex<Settings>,
    records: Mutex<Vec<Record>>,
    activity: Mutex<Activity>,
    catalog: Mutex<Catalog>,
    open: Mutex<HashMap<String, Arc<Library>>>,
    /// Since the program was opened, whether it went well or not.
    repair_was_tried: Mutex<HashSet<String>>,
    imports: Mutex<transfer::Imports>,
    installed: Mutex<Vec<state::Installed>>,
    session: Mutex<account::Session>,
    /// Whoever opens or renews the session holds it: see `Service::token`.
    entering: Arc<Mutex<()>>,
    /// The libraries that are being synchronized now, and the ones whose last try failed.
    syncing: Mutex<HashMap<String, SyncState>>,
    /// What each library had not sent when it began to synchronize: meanwhile it cannot be counted.
    unsent: Mutex<HashMap<String, u32>>,
    /// While it is on, nothing goes out or comes in: «Work offline», and closing the program.
    offline: Arc<AtomicBool>,
    /// See `Service::sending`.
    sending: Mutex<()>,
    /// Whoever checks what is ready of the community library holds it, and the rest wait for what comes out.
    checking: Mutex<()>,
    notices: Mutex<Vec<Notice>>,
}

/// What could not be read when the program started.
struct Damaged {
    settings: bool,
    list: bool,
}

pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The folder of the program in the place that each system has for that.
pub fn default_home() -> Option<PathBuf> {
    // For a copy on a USB stick, and to try things without touching the real libraries.
    if let Some(dir) = std::env::var_os(other_settings::DATA_DIR).filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    usual_home()
}

fn usual_home() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join(APP_COMMAND))
}

impl Service {
    /// Opens the libraries of this person, and makes the first ones if it is the first time. It only fails if there
    /// cannot be a folder for the program: anything else that is damaged is left out, and the person finds a notice.
    pub fn open(
        dir: &Path,
        system: Arc<dyn System>,
        keychain: Arc<dyn Keychain>,
        sites: Sites,
    ) -> ApiResult<Service> {
        let home = Home::keep(dir).map_err(error::disk)?;
        let (service, damaged) = Service::read(home, system, keychain, sites);
        let settings = service.settings();
        service.cut(settings.privacy.offline);
        service.home.sweep();
        if damaged.settings {
            // What was understood takes the place of the damaged file, which is already put aside. If it cannot be read
            // or written now, there is another start tomorrow.
            let _ = service.home.change(SETTINGS, &settings, |_| Ok(()));
            service.notice(NoticeKind::SettingsDamaged, Vec::new());
        }
        service.first_libraries(damaged.list);
        service.forget_again();
        Ok(service)
    }

    fn with(
        home: Home,
        system: Arc<dyn System>,
        keychain: Arc<dyn Keychain>,
        sites: Sites,
    ) -> Service {
        Service::read(home, system, keychain, sites).0
    }

    fn read(
        home: Home,
        system: Arc<dyn System>,
        keychain: Arc<dyn Keychain>,
        sites: Sites,
    ) -> (Service, Damaged) {
        let (settings, bad_settings) = look::read(&home);
        let (mut records, bad_list) = match home.read::<Vec<Record>>(LIBRARIES) {
            Ok((records, how)) => (
                records,
                !matches!(how, Understood::Missing | Understood::Whole),
            ),
            Err(_) => (Vec::new(), true),
        };
        records.retain(|r| records::is_id(&r.id));
        let service = Service {
            settings: Mutex::new(settings),
            records: Mutex::new(records),
            activity: Mutex::new(home.load(ACTIVITY)),
            catalog: Mutex::default(),
            open: Mutex::default(),
            repair_was_tried: Mutex::default(),
            imports: Mutex::default(),
            installed: Mutex::new(home.load(INSTALLED)),
            session: Mutex::new(account::Session::load(&home)),
            entering: Arc::default(),
            syncing: Mutex::default(),
            unsent: Mutex::default(),
            offline: Arc::default(),
            sending: Mutex::default(),
            checking: Mutex::default(),
            notices: Mutex::new(home.load(NOTICES)),
            home,
            system,
            keychain,
            sites,
        };
        let damaged = Damaged {
            settings: bad_settings,
            list: bad_list,
        };
        (service, damaged)
    }

    pub fn settings(&self) -> Settings {
        lock(&self.settings).clone()
    }

    /// The language of the person: the one they chose or the one of the system.
    pub fn language(&self) -> Lang {
        lock(&self.settings)
            .language
            .unwrap_or_else(|| self.system_language())
    }

    fn system_language(&self) -> Lang {
        self.system
            .language()
            .and_then(|l| Lang::parse_loose(&l))
            .unwrap_or(Lang::En)
    }

    /// Who signs what is written here.
    fn writer(&self) -> Writer {
        let account = lock(&self.session).public();
        let name = lock(&self.settings).author_name.trim().to_owned();
        match account {
            Some(a) => Writer {
                name: if name.is_empty() {
                    a.login.clone()
                } else {
                    name
                },
                email: a.private_email(),
            },
            None => Writer::local(&name),
        }
    }

    /// Fails if the person chose to work without internet. Everything that uses the network asks here first.
    fn online(&self) -> ApiResult<()> {
        if self.offline.load(Ordering::Relaxed) {
            Err(ErrorCode::Offline.into())
        } else {
            Ok(())
        }
    }

    fn changed(&self, library: &str) {
        self.system.changed(Changed::Library {
            id: library.to_owned(),
        });
    }

    /// Stops what is using the network, before closing.
    pub fn stop(&self) {
        self.cut(true);
    }

    /// Opens an address only if it is one of those that a browser can open without surprises.
    fn open_address(&self, url: &str) -> ApiResult<()> {
        let good = library_core::markdown::openable(url).ok_or(ErrorCode::BadAddress)?;
        self.system.open_link(&good)
    }
}

impl Api for Service {
    fn app_info(&self, _: AppInfoOrder) -> ApiResult<AppInfo> {
        Ok(AppInfo {
            name: APP_NAME.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            platform: std::env::consts::OS.into(),
            data_dir: self.home.dir().display().to_string(),
            system_language: self.system_language(),
            keychain: self.keychain.works(),
            community_online: self.sites.community.is_some(),
            sign_in_with_code: self.sites.client_id.is_some(),
            updates: self.system.updates(),
            quick_command: self.system.quick_command(),
        })
    }
    fn check_update(&self, _: CheckUpdate) -> ApiResult<Option<UpdateInfo>> {
        self.online()?;
        self.system.check_update()
    }
    fn install_update(&self, _: InstallUpdate) -> ApiResult<()> {
        self.online()?;
        self.system.install_update()
    }
    fn get_settings(&self, _: GetSettings) -> ApiResult<Settings> {
        Ok(self.settings())
    }
    fn save_settings(&self, o: SaveSettings) -> ApiResult<Settings> {
        self.change_settings(o.settings)
    }
    fn try_quick_keys(&self, _: TryQuickKeys) -> ApiResult<()> {
        self.system.try_quick_keys()?;
        self.quick_keys_work(true);
        Ok(())
    }
    fn open_link(&self, o: OpenLink) -> ApiResult<()> {
        self.open_address(&o.url)
    }
    fn copy_text(&self, o: CopyText) -> ApiResult<()> {
        if o.text.len() > library_core::file::MAX_FILE * 2 {
            return Err(ErrorCode::TooBig.into());
        }
        self.system.copy(&o.text)
    }
    fn show_main(&self, o: ShowMain) -> ApiResult<()> {
        self.system.show_main(o.item.as_ref())
    }
    fn close_quick(&self, _: CloseQuick) -> ApiResult<()> {
        self.system.close_quick()
    }
    fn list_notices(&self, _: ListNotices) -> ApiResult<Vec<Notice>> {
        Ok(self.notices())
    }
    fn dismiss_notice(&self, o: DismissNotice) -> ApiResult<()> {
        self.dismiss(&o.id)
    }
    fn pick_background(&self, _: PickBackground) -> ApiResult<Option<String>> {
        self.choose_background()
    }
    fn get_background(&self, _: GetBackground) -> ApiResult<Option<String>> {
        self.background()
    }
    fn export_theme(&self, o: ExportTheme) -> ApiResult<Option<SavedFile>> {
        self.theme_out(o.theme)
    }
    fn import_theme(&self, _: ImportTheme) -> ApiResult<Option<Theme>> {
        self.theme_in()
    }

    fn list_libraries(&self, _: ListLibraries) -> ApiResult<Vec<LibraryInfo>> {
        self.libraries()
    }
    fn create_library(&self, o: CreateLibrary) -> ApiResult<LibraryInfo> {
        self.new_library(o.draft)
    }
    fn update_library(&self, o: UpdateLibrary) -> ApiResult<LibraryInfo> {
        self.rename_library(&o.library, o.draft)
    }
    fn remove_library(&self, o: RemoveLibrary) -> ApiResult<()> {
        self.take_away_library(&o.library)
    }
    fn trust_library(&self, o: TrustLibrary) -> ApiResult<LibraryInfo> {
        self.trust(&o.library, o.trusted)
    }
    fn show_in_folder(&self, o: ShowInFolder) -> ApiResult<()> {
        self.reveal(&o.library, o.item.as_ref())
    }
    fn library_problems(&self, o: LibraryProblems) -> ApiResult<Vec<SkippedFile>> {
        self.problems_of(&o.library)
    }

    fn list_items(&self, o: ListItems) -> ApiResult<ItemsPage> {
        self.items(&o.query)
    }
    fn get_item(&self, o: GetItem) -> ApiResult<ItemDetail> {
        self.item(&o.item, o.lang)
    }
    fn read_support_file(&self, o: ReadSupportFile) -> ApiResult<SupportText> {
        self.support_text(&o.item, o.file)
    }
    fn looks_good(&self, o: LooksGood) -> ApiResult<ItemDetail> {
        self.say_it_is_fine(&o.item, &o.fingerprint)
    }
    fn check_item(&self, o: CheckItem) -> ApiResult<CheckReport> {
        Ok(library_core::checks::check(&items::text_of(o.draft)))
    }
    fn preview(&self, o: Preview) -> ApiResult<String> {
        if o.markdown.len() > library_core::file::MAX_FILE {
            return Err(ErrorCode::TooBig.into());
        }
        Ok(library_core::markdown::to_safe_html(&o.markdown))
    }
    fn save_item(&self, o: SaveItemOrder) -> ApiResult<ItemDetail> {
        self.save(o.save, None)
    }
    fn delete_item(&self, o: DeleteItem) -> ApiResult<()> {
        self.delete(&o.item)
    }
    fn list_deleted(&self, o: ListDeleted) -> ApiResult<Vec<DeletedItem>> {
        self.deleted(&o.library)
    }
    fn restore_deleted(&self, o: RestoreDeleted) -> ApiResult<ItemDetail> {
        self.undelete(&o.item)
    }
    fn copy_item(&self, o: CopyItemOrder) -> ApiResult<ItemDetail> {
        self.copy(o.copy)
    }
    fn list_versions(&self, o: ListVersions) -> ApiResult<Vec<VersionInfo>> {
        self.versions(&o.item, o.lang)
    }
    fn get_version(&self, o: GetVersion) -> ApiResult<ItemDetail> {
        self.version(&o.item, o.lang, &o.version)
    }
    fn compare(&self, o: Compare) -> ApiResult<Vec<DiffLine>> {
        self.difference(&o.item, o.lang, &o.from, o.to.as_deref())
    }
    fn restore_version(&self, o: RestoreVersion) -> ApiResult<ItemDetail> {
        self.go_back(&o.item, o.lang, &o.version)
    }
    fn set_favorite(&self, o: SetFavorite) -> ApiResult<()> {
        self.favorite(&o.item, o.favorite)
    }
    fn mark_used(&self, o: MarkUsed) -> ApiResult<()> {
        self.used(&o.item, o.blanks)
    }
    fn forget_activity(&self, _: ForgetActivity) -> ApiResult<()> {
        self.forget()
    }
    fn recent_items(&self, o: RecentItems) -> ApiResult<Vec<ItemCard>> {
        self.recent(o.limit)
    }

    fn list_collections(&self, _: ListCollections) -> ApiResult<Vec<Collection>> {
        self.collections()
    }
    fn save_collection(&self, o: SaveCollection) -> ApiResult<Collection> {
        self.put_collection(o.draft)
    }
    fn delete_collection(&self, o: DeleteCollection) -> ApiResult<()> {
        self.drop_collection(&o.id, o.expected.as_deref())
    }

    fn export_item(&self, o: ExportItem) -> ApiResult<Option<SavedFile>> {
        self.item_out(&o.item, o.lang, o.format)
    }
    fn export_library(&self, o: ExportLibrary) -> ApiResult<Option<SavedFile>> {
        self.library_out(&o.library)
    }
    fn import_preview(&self, o: ImportPreviewOrder) -> ApiResult<Option<ImportPreview>> {
        self.look_at_files(o.from, &o.library)
    }
    fn import_from_url(&self, o: ImportFromUrl) -> ApiResult<ImportPreview> {
        self.noticing(None, || self.look_at_address(&o.url, &o.library))
    }
    fn import_confirm(&self, o: ImportConfirm) -> ApiResult<Vec<ItemRef>> {
        self.bring(o.choice)
    }
    fn backup_save(&self, o: BackupSave) -> ApiResult<Option<BackupSaved>> {
        self.backup_out(&o.password)
    }
    fn backup_restore(&self, o: BackupRestore) -> ApiResult<Option<BackupRestored>> {
        self.backup_in(&o.password)
    }

    fn list_ai_tools(&self, _: ListAiTools) -> ApiResult<Vec<AiTool>> {
        self.ai_tools()
    }
    fn connect_ai_tool(&self, o: ConnectAiTool) -> ApiResult<AiTool> {
        self.connect_tool(&o.tool, o.connect)
    }
    fn show_settings_copies(&self, o: ShowSettingsCopies) -> ApiResult<()> {
        self.show_copies(&o.tool)
    }
    fn install_item(&self, o: InstallItem) -> ApiResult<InstalledItem> {
        self.install(
            &o.item,
            o.lang,
            &o.tool,
            o.replace_changes,
            o.expected.as_deref(),
        )
    }
    fn uninstall_item(&self, o: UninstallItem) -> ApiResult<()> {
        self.uninstall(&o.item, &o.tool)
    }
    fn list_installed(&self, _: ListInstalled) -> ApiResult<Vec<InstalledItem>> {
        self.installed()
    }

    fn get_account(&self, _: GetAccount) -> ApiResult<Option<Account>> {
        Ok(self.account())
    }
    fn sign_in_start(&self, o: SignInStart) -> ApiResult<SignInCode> {
        self.start_sign_in(o.purpose)
    }
    fn sign_in_poll(&self, _: SignInPoll) -> ApiResult<SignInProgress> {
        self.poll_sign_in()
    }
    fn sign_in_with_token(&self, o: SignInWithToken) -> ApiResult<Account> {
        self.sign_in_by_hand(&o.token)
    }
    fn sign_out(&self, _: SignOut) -> ApiResult<()> {
        self.leave_account()
    }

    fn list_organizations(&self, _: ListOrganizations) -> ApiResult<Vec<Organization>> {
        self.noticing(None, || self.organizations())
    }
    fn check_sharing(&self, o: CheckSharing) -> ApiResult<SharingCheck> {
        self.before_sharing(&o.library)
    }
    fn share_library(&self, o: ShareLibraryOrder) -> ApiResult<LibraryInfo> {
        self.noticing(None, || self.share(o.share))
    }
    fn stop_sharing(&self, o: StopSharing) -> ApiResult<LibraryInfo> {
        self.unshare(&o.library)
    }
    fn join_library(&self, o: JoinLibrary) -> ApiResult<LibraryInfo> {
        self.noticing(None, || self.join(&o.url, o.site_is_known))
    }
    fn sync_library(&self, o: SyncLibrary) -> ApiResult<SyncReport> {
        self.sync(&o.library, &o.decisions, o.allow, o.accept)
    }
    fn list_people(&self, o: ListPeople) -> ApiResult<People> {
        self.noticing(Some(&o.library), || self.people(&o.library))
    }
    fn invite(&self, o: Invite) -> ApiResult<People> {
        self.noticing(Some(&o.library), || {
            self.add_person(&o.library, &o.login, o.role)
        })
    }
    fn change_role(&self, o: ChangeRole) -> ApiResult<People> {
        self.noticing(Some(&o.library), || {
            self.set_role(&o.library, &o.login, o.role)
        })
    }
    fn remove_person(&self, o: RemovePerson) -> ApiResult<People> {
        self.noticing(Some(&o.library), || self.take_out(&o.library, &o.login))
    }
    fn cancel_invitation(&self, o: CancelInvitation) -> ApiResult<People> {
        self.noticing(Some(&o.library), || self.withdraw(&o.library, o.id))
    }
    fn my_invitations(&self, _: MyInvitations) -> ApiResult<Vec<InvitationForMe>> {
        self.noticing(None, || self.invitations())
    }
    fn answer_invitation(&self, o: AnswerInvitation) -> ApiResult<Option<LibraryInfo>> {
        self.noticing(None, || self.answer(o.id, o.accept))
    }

    fn propose(&self, o: Propose) -> ApiResult<Proposal> {
        let id = o.proposal.to_library.clone();
        self.noticing(Some(&id), || self.send_proposal(o.proposal))
    }
    fn check_proposal(&self, o: CheckProposal) -> ApiResult<SharingCheck> {
        self.before_proposing(o.proposal)
    }
    fn list_proposals(&self, o: ListProposals) -> ApiResult<Vec<Proposal>> {
        self.noticing(Some(&o.library), || self.proposals(&o.library))
    }
    fn get_proposal(&self, o: GetProposal) -> ApiResult<ProposalDetail> {
        self.noticing(Some(&o.library), || self.proposal(&o.library, o.number))
    }
    fn decide_proposal(&self, o: DecideProposalOrder) -> ApiResult<Proposal> {
        let id = o.decision.library.clone();
        self.noticing(Some(&id), || self.decide(o.decision))
    }
}

/// Used where a path of the interface has to name something that exists.
pub(crate) fn known_place(path: &ItemPath) -> ApiResult<()> {
    if library_core::place::is_slug(&path.slug) {
        Ok(())
    } else {
        Err(fail(ErrorCode::BadRequest, "not a place"))
    }
}
