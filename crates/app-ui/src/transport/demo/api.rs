//! The orders, answered from memory.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap, HashSet};

use app_shared::*;
use library_core::safety::for_a_list;
use library_core::search::{Doc, Index, line_with};
use library_core::{ItemKind, ItemPath, ItemText, Lang, checks, file, fingerprint, markdown, text};
use serde_json::Value;
use wasm_bindgen::JsValue;

use super::samples::{COMMUNITY, OWN, Sample, TWIN};
use super::together::{KEY, Together, community_online, decide_is};
use super::{announce, events, in_out, missing, texts};
use crate::dom::page_parameter;

mod collections;
mod items;
mod sharing;
mod start;

use self::items::{as_draft, as_text, pick};
pub(super) use self::start::read;
use self::start::{by_an_ai, library};

const DAY: i64 = 86_400;

fn now() -> i64 {
    (js_sys::Date::now() / 1000.0) as i64
}

#[derive(Clone)]
struct Version {
    info: VersionInfo,
    lang: Lang,
    text: ItemText,
}

#[derive(Clone)]
struct Stored {
    item: ItemRef,
    texts: BTreeMap<Lang, ItemText>,
    favorite: bool,
    used: u32,
    updated: i64,
    last: HashMap<String, String>,
    versions: Vec<Version>,
    /// The texts of an AI that the person said to be fine, by their fingerprint.
    looked: Vec<String>,
}

pub struct Demo {
    settings: RefCell<Settings>,
    libraries: RefCell<Vec<LibraryInfo>>,
    items: RefCell<Vec<Stored>>,
    deleted: RefCell<Vec<(Stored, i64)>>,
    collections: RefCell<Vec<Collection>>,
    account: RefCell<Option<Account>>,
    tools: RefCell<Vec<AiTool>>,
    installed: RefCell<Vec<InstalledItem>>,
    sharing: sharing::Sharing,
    import: RefCell<Option<ImportPreview>>,
    together: Together,
    events: events::Events,
    touched: Cell<bool>,
    /// The program keeps a picture of the person.
    picture: Cell<bool>,
    polls: Cell<u32>,
    next: Cell<u32>,
}

impl Demo {
    fn count(&self) {
        let items = self.items.borrow();
        for library in self.libraries.borrow_mut().iter_mut() {
            library.items = items
                .iter()
                .filter(|i| i.item.library == library.id)
                .count() as u32;
        }
    }

    fn number(&self) -> u32 {
        self.next.set(self.next.get() + 1);
        self.next.get()
    }

    pub(super) fn library(&self, id: &str) -> ApiResult<LibraryInfo> {
        self.libraries
            .borrow()
            .iter()
            .find(|l| l.id == id)
            .cloned()
            .ok_or_else(missing)
    }

    fn change_library(
        &self,
        id: &str,
        change: impl FnOnce(&mut LibraryInfo),
    ) -> ApiResult<LibraryInfo> {
        let library = {
            let mut all = self.libraries.borrow_mut();
            let library = all.iter_mut().find(|l| l.id == id).ok_or_else(missing)?;
            change(library);
            sharing::count_unsent(library);
            library.clone()
        };
        announce(Changed::Libraries);
        Ok(library)
    }

    fn stored(&self, item: &ItemRef) -> ApiResult<Stored> {
        self.items
            .borrow()
            .iter()
            .find(|s| s.item == *item)
            .cloned()
            .ok_or_else(missing)
    }

    fn change_item(&self, item: &ItemRef, change: impl FnOnce(&mut Stored)) -> ApiResult<()> {
        self.items
            .borrow_mut()
            .iter_mut()
            .find(|s| s.item == *item)
            .map(change)
            .ok_or_else(missing)?;
        announce(Changed::Library {
            id: item.library.clone(),
        });
        Ok(())
    }

    /// Whether somebody else has already done something here. From now on, yes.
    pub(super) fn touch(&self) -> bool {
        self.touched.replace(true)
    }

    fn me(&self) -> Option<String> {
        self.account.borrow().as_ref().map(|a| a.login.clone())
    }

    /// Proposals and shared texts are on the internet.
    fn online(&self) -> ApiResult<()> {
        if self.settings.borrow().privacy.offline {
            return Err(ErrorCode::Offline.into());
        }
        Ok(())
    }

    /// The library as it would be after a decision: each place, with its text or without it.
    fn rewrite(&self, library: &str, path: ItemPath, text: Option<ItemDraft>) {
        let item = ItemRef {
            library: library.into(),
            path,
        };
        let _ = match text {
            Some(text) => self.put(item, as_text(text), "synced").map(|_| ()),
            None => self.delete_item(DeleteItem { item }),
        };
    }

    fn settle(&self, library: &str, conflict: Conflict, choice: Choice) {
        let Conflict {
            path, mine, theirs, ..
        } = conflict;
        match choice {
            Choice::Mine => self.rewrite(library, path, mine),
            Choice::Theirs => self.rewrite(library, path, theirs),
            Choice::Both => {
                self.rewrite(library, path.clone(), theirs);
                if let Some(mut mine) = mine {
                    mine.meta.title += " (2)";
                    let slug = self.free_slug(library, path.kind, &mine.meta.title);
                    self.rewrite(library, ItemPath { slug, ..path }, Some(mine));
                }
            }
        }
    }
}

fn saved(name: &str) -> Option<SavedFile> {
    Some(SavedFile {
        path: format!("/home/ana/Descargas/{name}"),
        left_out: 0,
    })
}

/// `?cancel=1`: the person closes the dialogs of the system without choosing.
fn cancelled() -> bool {
    page_parameter("cancel").is_some()
}

/// Leaves in the page something that a real program would do outside of it.
fn leave_for_tests(name: &str, value: JsValue) -> ApiResult<()> {
    js_sys::Reflect::set(&js_sys::global(), &name.into(), &value)
        .map(|_| ())
        .map_err(|_| ErrorCode::Internal.into())
}

impl Api for Demo {
    fn app_info(&self, _: AppInfoOrder) -> ApiResult<AppInfo> {
        Ok(AppInfo {
            name: APP_NAME.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            platform: page_parameter("platform").unwrap_or_else(|| "windows".into()),
            data_dir: "/home/ana/.local/share/larla".into(),
            system_language: Lang::Es,
            keychain: sharing::keychain(),
            community_online: community_online(),
            sign_in_with_code: sharing::with_code(),
            updates: page_parameter("update").as_deref() != Some("never"),
            quick_command: events::quick_command(),
        })
    }
    fn check_update(&self, _: CheckUpdate) -> ApiResult<Option<UpdateInfo>> {
        if self.settings.borrow().privacy.offline {
            return Err(ErrorCode::Offline.into());
        }
        let by_hand = page_parameter("platform").as_deref() == Some("linux");
        let notes =
            "Faster search.\nThe side panel can be hidden.\n<b>This is text</b>, not a page.";
        Ok(page_parameter("update").map(|version| UpdateInfo {
            version,
            notes: if by_hand { "" } else { notes }.into(),
            by_hand,
        }))
    }
    fn install_update(&self, _: InstallUpdate) -> ApiResult<()> {
        Ok(())
    }
    fn get_settings(&self, _: GetSettings) -> ApiResult<Settings> {
        Ok(self.settings.borrow().clone())
    }
    fn try_quick_keys(&self, _: TryQuickKeys) -> ApiResult<()> {
        self.events.try_quick_keys()
    }
    fn save_settings(&self, order: SaveSettings) -> ApiResult<Settings> {
        events::outside(&self.settings.borrow(), &order.settings)?;
        let offline = order.settings.privacy.offline && !self.settings.borrow().privacy.offline;
        if offline && events::forgets_offline() {
            self.settings.borrow_mut().privacy.offline = true;
            announce(Changed::Settings);
            return Err(ApiError::new(ErrorCode::DiskFailed)
                .field("offline")
                .detail("it is offline, but it will not be remembered: No space left on device"));
        }
        let mut settings = order.settings;
        // AIs only write in what lives on this computer. What was chosen before being shared is let go.
        if let Some(id) = &settings.ai.write_to {
            let own = [LibraryKind::Personal, LibraryKind::Local];
            let fine = self
                .library(id)
                .is_ok_and(|l| own.contains(&l.kind) && l.can_edit && l.remote.is_none());
            if !fine && self.settings.borrow().ai.write_to.as_ref() != Some(id) {
                return Err(ApiError::new(ErrorCode::Invalid).field("ai"));
            }
            settings.ai.write_to = settings.ai.write_to.filter(|_| fine);
        }
        *self.settings.borrow_mut() = settings.clone();
        announce(Changed::Settings);
        Ok(settings)
    }
    fn open_link(&self, order: OpenLink) -> ApiResult<()> {
        markdown::openable(&order.url).ok_or(ErrorCode::BadAddress)?;
        leave_for_tests("demoLink", order.url.into())
    }
    fn copy_text(&self, order: CopyText) -> ApiResult<()> {
        leave_for_tests("demoCopied", order.text.into())
    }
    fn show_main(&self, _: ShowMain) -> ApiResult<()> {
        Ok(())
    }
    fn close_quick(&self, _: CloseQuick) -> ApiResult<()> {
        leave_for_tests("demoClosed", true.into())
    }
    fn pick_background(&self, _: PickBackground) -> ApiResult<Option<String>> {
        if cancelled() {
            return Ok(None);
        }
        self.picture.set(true);
        self.get_background(GetBackground {})
    }
    fn get_background(&self, _: GetBackground) -> ApiResult<Option<String>> {
        if !self.picture.get() {
            return Ok(None);
        }
        // An evening with a bright moon: dark and light at once, the hardest picture to read over.
        Ok(Some(include_str!("picture.txt").into()))
    }
    fn export_theme(&self, order: ExportTheme) -> ApiResult<Option<SavedFile>> {
        if cancelled() {
            return Ok(None);
        }
        Ok(saved(&format!("{}.json", order.theme.id)))
    }
    fn import_theme(&self, _: ImportTheme) -> ApiResult<Option<Theme>> {
        if cancelled() {
            return Ok(None);
        }
        let mut theme = crate::theme::built_in_themes().swap_remove(2);
        theme.id = "shared-by-ana".into();
        theme.name = "Mar de Ana".into();
        Ok(Some(theme))
    }

    fn list_libraries(&self, _: ListLibraries) -> ApiResult<Vec<LibraryInfo>> {
        Ok(self.libraries.borrow().clone())
    }
    fn create_library(&self, order: CreateLibrary) -> ApiResult<LibraryInfo> {
        let LibraryDraft {
            name,
            description,
            color,
        } = order.draft;
        if name.trim().is_empty() {
            return Err(ApiError::new(ErrorCode::Invalid).field("name"));
        }
        let made = library(
            &format!("library-{}", self.number()),
            &name,
            &description,
            LibraryKind::Local,
            &color,
        );
        self.libraries.borrow_mut().push(made.clone());
        announce(Changed::Libraries);
        Ok(made)
    }
    fn update_library(&self, order: UpdateLibrary) -> ApiResult<LibraryInfo> {
        if order.draft.name.trim().is_empty() {
            return Err(ApiError::new(ErrorCode::Invalid).field("name"));
        }
        self.change_library(&order.library, |l| {
            l.name = order.draft.name;
            l.description = order.draft.description;
            l.color = order.draft.color;
        })
    }
    fn remove_library(&self, order: RemoveLibrary) -> ApiResult<()> {
        if self.library(&order.library)?.kind == LibraryKind::Personal {
            return Err(ErrorCode::NotAllowed.into());
        }
        self.libraries
            .borrow_mut()
            .retain(|l| l.id != order.library);
        self.items
            .borrow_mut()
            .retain(|i| i.item.library != order.library);
        announce(Changed::Libraries);
        announce(Changed::Library { id: order.library });
        Ok(())
    }
    fn trust_library(&self, order: TrustLibrary) -> ApiResult<LibraryInfo> {
        self.change_library(&order.library, |l| l.trusted = order.trusted)
    }
    fn show_in_folder(&self, _: ShowInFolder) -> ApiResult<()> {
        Ok(())
    }
    fn library_problems(&self, order: LibraryProblems) -> ApiResult<Vec<SkippedFile>> {
        Ok(events::problems(&order.library))
    }

    fn list_items(&self, order: ListItems) -> ApiResult<ItemsPage> {
        Ok(self.page(&order.query))
    }
    fn get_item(&self, order: GetItem) -> ApiResult<ItemDetail> {
        let lang = order.lang.or(self.settings.borrow().language);
        self.detail(&self.stored(&order.item)?, lang)
    }
    fn check_item(&self, order: CheckItem) -> ApiResult<CheckReport> {
        Ok(library_core::checks::check(&as_text(order.draft)))
    }
    fn preview(&self, order: Preview) -> ApiResult<String> {
        Ok(markdown::to_safe_html(&order.markdown))
    }
    fn save_item(&self, order: SaveItemOrder) -> ApiResult<ItemDetail> {
        self.save(order)
    }
    fn delete_item(&self, order: DeleteItem) -> ApiResult<()> {
        self.delete(order)
    }
    fn list_deleted(&self, order: ListDeleted) -> ApiResult<Vec<DeletedItem>> {
        self.deleted_in(order)
    }
    fn restore_deleted(&self, order: RestoreDeleted) -> ApiResult<ItemDetail> {
        self.bring_back(order)
    }
    fn copy_item(&self, order: CopyItemOrder) -> ApiResult<ItemDetail> {
        self.copy(order)
    }
    fn list_versions(&self, order: ListVersions) -> ApiResult<Vec<VersionInfo>> {
        self.versions_of(order)
    }
    fn get_version(&self, order: GetVersion) -> ApiResult<ItemDetail> {
        self.as_it_was(order)
    }
    fn compare(&self, order: Compare) -> ApiResult<Vec<DiffLine>> {
        self.compared(order)
    }
    fn restore_version(&self, order: RestoreVersion) -> ApiResult<ItemDetail> {
        self.go_back(order)
    }
    fn set_favorite(&self, order: SetFavorite) -> ApiResult<()> {
        self.items
            .borrow_mut()
            .iter_mut()
            .find(|s| s.item == order.item)
            .ok_or_else(missing)?
            .favorite = order.favorite;
        Ok(())
    }
    fn mark_used(&self, order: MarkUsed) -> ApiResult<()> {
        self.change_item(&order.item, |s| {
            s.used += 1;
            s.last.extend(order.blanks);
        })
    }
    fn forget_activity(&self, _: ForgetActivity) -> ApiResult<()> {
        for stored in self.items.borrow_mut().iter_mut() {
            stored.used = 0;
            stored.last.clear();
        }
        announce(Changed::Library {
            id: "personal".into(),
        });
        Ok(())
    }
    fn recent_items(&self, order: RecentItems) -> ApiResult<Vec<ItemCard>> {
        let query = ItemsQuery {
            lang: self.settings.borrow().language,
            sort: Sort::MostUsed,
            limit: order.limit,
            ..ItemsQuery::default()
        };
        Ok(self
            .page(&query)
            .items
            .into_iter()
            .filter(|c| c.used > 0)
            .collect())
    }

    fn list_notices(&self, _: ListNotices) -> ApiResult<Vec<Notice>> {
        Ok(self.events.notices())
    }
    fn dismiss_notice(&self, order: DismissNotice) -> ApiResult<()> {
        self.events.dismiss(&order.id);
        Ok(())
    }
    fn read_support_file(&self, order: ReadSupportFile) -> ApiResult<SupportText> {
        let stored = self.stored(&order.item)?;
        let text = pick(&stored, self.settings.borrow().language).ok_or_else(missing)?;
        texts::support_file(&order.item, text, &order.file)
    }
    fn looks_good(&self, order: LooksGood) -> ApiResult<ItemDetail> {
        self.looked_at(order)
    }

    fn list_collections(&self, _: ListCollections) -> ApiResult<Vec<Collection>> {
        let mut all = self.collections.borrow().clone();
        for one in &mut all {
            one.items.retain(|i| self.stored(i).is_ok());
        }
        Ok(all)
    }
    fn save_collection(&self, order: SaveCollection) -> ApiResult<Collection> {
        self.keep_collection(order)
    }
    fn delete_collection(&self, order: DeleteCollection) -> ApiResult<()> {
        self.drop_collection(order)
    }

    fn export_item(&self, order: ExportItem) -> ApiResult<Option<SavedFile>> {
        let extension = match order.format {
            ExportFormat::Markdown => "md",
            ExportFormat::PlainText => "txt",
            ExportFormat::SkillZip => "zip",
        };
        Ok(saved(&format!("{}.{extension}", order.item.path.slug)))
    }
    fn export_library(&self, order: ExportLibrary) -> ApiResult<Option<SavedFile>> {
        let left_out = sharing::stay_out();
        Ok(saved(&format!("{}.zip", order.library)).map(|file| SavedFile { left_out, ..file }))
    }
    fn import_preview(&self, order: ImportPreviewOrder) -> ApiResult<Option<ImportPreview>> {
        let from = match order.from {
            ImportFrom::Files => "mis-prompts.zip",
            ImportFrom::Folder => "/home/ana/Documentos/prompts",
        };
        let id = format!("import-{}", self.number());
        let preview = in_out::look(from.into(), false, &order.library, id)?;
        *self.import.borrow_mut() = preview.clone();
        Ok(preview)
    }
    fn import_from_url(&self, order: ImportFromUrl) -> ApiResult<ImportPreview> {
        if self.settings.borrow().privacy.offline {
            return Err(ErrorCode::Offline.into());
        }
        let place = order.url.trim().trim_start_matches("https://");
        if !place.starts_with("github.com/") || place.split('/').count() < 3 {
            return Err(ErrorCode::BadAddress.into());
        }
        let id = format!("import-{}", self.number());
        let preview = in_out::look(format!("https://{place}"), true, &order.library, id)?;
        *self.import.borrow_mut() = preview.clone();
        preview.ok_or_else(missing)
    }
    fn import_confirm(&self, order: ImportConfirm) -> ApiResult<Vec<ItemRef>> {
        let ImportChoice {
            preview,
            entries,
            library,
        } = order.choice;
        let found = self
            .import
            .borrow()
            .clone()
            .filter(|p| p.id == preview && !in_out::is_gone())
            .ok_or_else(missing)?;
        let chosen = found
            .entries
            .into_iter()
            .filter(|e| entries.contains(&e.index));
        chosen
            .map(|e| {
                let path = ItemPath {
                    kind: e.draft.meta.kind,
                    slug: self.free_slug(&library, e.draft.meta.kind, &e.draft.meta.title),
                };
                let item = ItemRef {
                    library: library.clone(),
                    path,
                };
                self.put(item.clone(), as_text(e.draft), "imported")
                    .map(|_| item)
            })
            .collect()
    }
    fn backup_save(&self, order: BackupSave) -> ApiResult<Option<BackupSaved>> {
        // The same limit as the program.
        if order.password.chars().count() < 10 {
            return Err(ApiError::new(ErrorCode::Invalid).field("password"));
        }
        if cancelled() {
            return Ok(None);
        }
        Ok(Some(events::saved(self.libraries.borrow().len() as u32)))
    }
    fn backup_restore(&self, order: BackupRestore) -> ApiResult<Option<BackupRestored>> {
        if cancelled() {
            return Ok(None);
        }
        if order.password != "demo" {
            return Err(ErrorCode::WrongPassword.into());
        }
        Ok(Some(events::restored(self.library("personal")?)))
    }

    fn list_ai_tools(&self, _: ListAiTools) -> ApiResult<Vec<AiTool>> {
        Ok(self.tools.borrow().clone())
    }
    fn connect_ai_tool(&self, order: ConnectAiTool) -> ApiResult<AiTool> {
        let mut all = self.tools.borrow_mut();
        let tool = all
            .iter_mut()
            .find(|t| t.id == order.tool)
            .ok_or_else(missing)?;
        if texts::asked("ai", "busy") && !self.touch() {
            return Err(ApiError::new(ErrorCode::ChangedMeanwhile).field("config_file"));
        }
        in_out::connect(tool, order.connect)?;
        Ok(tool.clone())
    }
    fn show_settings_copies(&self, order: ShowSettingsCopies) -> ApiResult<()> {
        let all = self.tools.borrow();
        let copies = (all.iter().find(|t| t.id == order.tool)).and_then(|t| t.copies.as_ref());
        copies.map(|_| ()).ok_or_else(missing)
    }
    fn install_item(&self, order: InstallItem) -> ApiResult<InstalledItem> {
        self.changed_before_installing(&order.item)?;
        let stored = self.stored(&order.item)?;
        let trusted = self.library(&order.item.library)?.trusted;
        let tools = self.tools.borrow();
        let tool = tools
            .iter()
            .find(|t| t.id == order.tool)
            .ok_or_else(missing)?;
        let mut all = self.installed.borrow_mut();
        let by_ai = self.detail(&stored, order.lang)?.written_by_ai;
        let text = pick(&stored, order.lang).ok_or_else(missing)?;
        let path = in_out::may_install(&order, trusted, text, by_ai, tool, &all)?;
        let done = InstalledItem {
            lang: text.lang,
            title: text.meta.title.clone(),
            path,
            item: order.item,
            tool: order.tool,
            outdated: false,
            changed_outside: false,
            gone: false,
            same_name: texts::asked("ai", "same"),
        };
        all.retain(|i| i.item != done.item || i.tool != done.tool);
        all.push(done.clone());
        Ok(done)
    }
    fn uninstall_item(&self, order: UninstallItem) -> ApiResult<()> {
        self.installed
            .borrow_mut()
            .retain(|i| i.item != order.item || i.tool != order.tool);
        Ok(())
    }
    fn list_installed(&self, _: ListInstalled) -> ApiResult<Vec<InstalledItem>> {
        self.changed_with_the_sheet_open()?;
        let mut all = self.installed.borrow().clone();
        for item in &mut all {
            item.gone = self.stored(&item.item).is_err();
        }
        Ok(all)
    }

    fn get_account(&self, _: GetAccount) -> ApiResult<Option<Account>> {
        Ok(self.account.borrow().clone())
    }
    fn sign_in_start(&self, order: SignInStart) -> ApiResult<SignInCode> {
        self.start_account(order.purpose);
        self.polls.set(0);
        Ok(SignInCode {
            code: "WDJB-MJHT".into(),
            page: "https://github.com/login/device".into(),
            expires_in: 900,
            poll_every: 2,
        })
    }
    fn sign_in_poll(&self, _: SignInPoll) -> ApiResult<SignInProgress> {
        if sharing::cancelled() {
            return Err(ErrorCode::BadRequest.into());
        }
        self.polls.set(self.polls.get() + 1);
        if self.polls.get() < 3 {
            return Ok(SignInProgress::Waiting);
        }
        self.sign_in_with_token(SignInWithToken {
            token: "demo".into(),
        })
        .map(|account| SignInProgress::Done { account })
    }
    fn sign_in_with_token(&self, order: SignInWithToken) -> ApiResult<Account> {
        self.enter(&order.token)
    }
    fn sign_out(&self, _: SignOut) -> ApiResult<()> {
        *self.account.borrow_mut() = None;
        announce(Changed::Account);
        if events::session_stays() {
            self.events
                .happened(NoticeKind::SessionNotErased, None, &[]);
            announce(Changed::Libraries);
        }
        Ok(())
    }

    fn list_organizations(&self, _: ListOrganizations) -> ApiResult<Vec<Organization>> {
        self.my_organizations()
    }
    fn check_sharing(&self, order: CheckSharing) -> ApiResult<SharingCheck> {
        self.library(&order.library)?;
        self.before_checking(&order.library);
        let items = self.items.borrow();
        let mut found = Vec::new();
        for stored in items.iter().filter(|s| s.item.library == order.library) {
            for text in stored.texts.values() {
                let report = library_core::checks::check(text);
                found.extend(report.safety.into_iter().map(|finding| Blocked {
                    item: Some(stored.item.clone()),
                    title: text.meta.title.clone(),
                    allow_id: finding.values.last().cloned().unwrap_or_default(),
                    finding,
                }));
            }
        }
        let (blocked, others): (Vec<_>, Vec<_>) =
            found.into_iter().partition(|b| b.finding.blocks_sharing);
        Ok(SharingCheck {
            blocked,
            to_look_at: (self.unread(&order.library).into_iter())
                .chain(self.origins(&order.library))
                .chain((others.into_iter()).filter(|b| b.finding.code == "personal_data"))
                .collect(),
        })
    }
    fn share_library(&self, order: ShareLibraryOrder) -> ApiResult<LibraryInfo> {
        self.share(order.share)
    }
    fn stop_sharing(&self, order: StopSharing) -> ApiResult<LibraryInfo> {
        self.forget_halfway(&order.library);
        self.change_library(&order.library, |l| {
            l.kind = LibraryKind::Local;
            l.remote = None;
            l.sync = SyncState::LocalOnly;
            l.shut = false;
        })
    }
    fn join_library(&self, order: JoinLibrary) -> ApiResult<LibraryInfo> {
        self.join(&order)
    }
    fn sync_library(&self, order: SyncLibrary) -> ApiResult<SyncReport> {
        self.online()?;
        if let Some(answer) = self.sync_pretended(&order) {
            return answer;
        }
        let (report, settled) = self.together.sync(&order);
        for (conflict, choice) in settled {
            self.settle(&order.library, conflict, choice);
        }
        self.change_library(&order.library, |l| {
            l.sync = match report.conflicts.len() as u32 {
                0 if !report.blocked.is_empty() => SyncState::Pending { changes: 1 },
                0 => SyncState::UpToDate { at: Some(now()) },
                items => SyncState::NeedsDecision { items },
            };
        })?;
        Ok(report)
    }
    fn list_people(&self, order: ListPeople) -> ApiResult<People> {
        self.people(&order.library)
    }
    fn invite(&self, order: Invite) -> ApiResult<People> {
        self.send_invitation(order)
    }
    fn change_role(&self, order: ChangeRole) -> ApiResult<People> {
        self.change_people(&order.library, |people| {
            (people.members.iter_mut())
                .filter(|m| m.login == order.login)
                .for_each(|m| m.role = order.role)
        })
    }
    fn remove_person(&self, order: RemovePerson) -> ApiResult<People> {
        self.change_people(&order.library, |people| {
            people.members.retain(|m| m.login != order.login)
        })
    }
    fn cancel_invitation(&self, order: CancelInvitation) -> ApiResult<People> {
        self.change_people(&order.library, |people| {
            people.invitations.retain(|i| i.id != order.id)
        })
    }
    fn my_invitations(&self, _: MyInvitations) -> ApiResult<Vec<InvitationForMe>> {
        Ok(self.invitations_for_me())
    }
    fn answer_invitation(&self, order: AnswerInvitation) -> ApiResult<Option<LibraryInfo>> {
        self.answer(order.id, order.accept)
    }

    fn check_proposal(&self, order: CheckProposal) -> ApiResult<SharingCheck> {
        self.before_proposing(&order.proposal)
    }
    fn propose(&self, order: Propose) -> ApiResult<Proposal> {
        self.send_proposal(order.proposal)
    }
    fn list_proposals(&self, order: ListProposals) -> ApiResult<Vec<Proposal>> {
        self.online()?;
        self.library(&order.library)?;
        if order.library == "team" && self.me().is_none() {
            return Err(ErrorCode::NotSignedIn.into());
        }
        self.opens(&order.library)?;
        Ok(self.together.list(&order.library, self.me().as_deref()))
    }
    fn get_proposal(&self, order: GetProposal) -> ApiResult<ProposalDetail> {
        self.online()?;
        let can_edit = self.library(&order.library)?.can_edit;
        self.together
            .get(&order.library, order.number, self.me().as_deref(), can_edit)
    }
    fn decide_proposal(&self, order: DecideProposalOrder) -> ApiResult<Proposal> {
        self.online()?;
        let me = self.me().ok_or(ErrorCode::NotSignedIn)?;
        self.same_place(&order.decision.library)?;
        let (proposal, changes) = self.together.decide(&order.decision, Some(&me))?;
        for change in changes {
            self.rewrite(&proposal.library, change.path, change.after);
        }
        if decide_is("cut") {
            return Err(ErrorCode::NoConnection.into());
        }
        Ok(proposal)
    }
}
