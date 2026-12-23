//! What the program noticed by itself, what the system refuses and what came of a backup. The address of the page says
//! what happened: the table of `README.md` has the words.

use std::cell::{Cell, RefCell};

use app_shared::*;

use crate::dom::page_parameter;

/// Whether the list of words of a parameter has this one: `?notices=list,session`.
fn word(parameter: &str, word: &str) -> bool {
    page_parameter(parameter).is_some_and(|all| all.split(',').any(|w| w == word))
}

pub struct Events {
    notices: RefCell<Vec<Notice>>,
    /// They were tried once. The next time the other program has let go of them.
    keys_tried: Cell<bool>,
}

impl Events {
    pub fn new() -> Events {
        let events = Events {
            notices: RefCell::default(),
            keys_tried: Cell::default(),
        };
        use NoticeKind::*;
        let sales = "Ventas · Panadería Sol";
        let long = "guides/como-preparar-una-visita-comercial-larga.es (2).md";
        let page = "https://github.com/panaderia-sol/ventas";
        let usual = Settings::default().shortcuts.quick_window;
        let known: [(&str, NoticeKind, Option<&str>, &[&str]); 15] = [
            (
                "beside",
                FileKeptBeside,
                Some("team"),
                &[sales, "prompts/resumen-semanal.es (2).md"],
            ),
            ("settings", SettingsDamaged, None, &[]),
            ("list", ListDamaged, None, &["0"]),
            ("found", ListDamaged, None, &["2"]),
            (
                "repaired",
                LibraryRepaired,
                Some("personal"),
                &["My library", "versions.damaged"],
            ),
            ("rebuilt", LibraryRepaired, Some("team"), &[sales]),
            ("closed", LibraryClosed, Some("rota"), &["Notas antiguas"]),
            ("emptied", LibraryEmptied, Some("personal"), &["My library"]),
            ("beside", FileKeptBeside, Some("team"), &[sales, long]),
            (
                "beside",
                FileKeptBeside,
                Some("team"),
                &[sales, "library (2).yaml"],
            ),
            (
                "broken",
                NotUnderstood,
                Some("personal"),
                &[
                    "Receta del pan de espelta",
                    "prompts/receta-del-pan-de-espelta.es.md",
                ],
            ),
            ("session", SessionNotErased, None, &[]),
            ("page", PageNotChanged, Some("team"), &[sales, page]),
            ("about", DescriptionNotChanged, Some("team"), &[sales, page]),
            ("keys", QuickKeysDoNotWork, None, &[&usual]),
        ];
        for (name, what, library, values) in known {
            let since_the_start = name == "keys" && word("system", "keys");
            if word("notices", name) || word("notices", "all") || since_the_start {
                events.happened(what, library, values);
            }
        }
        events
    }

    pub fn happened(&self, what: NoticeKind, library: Option<&str>, values: &[&str]) {
        let values: Vec<String> = values.iter().map(|v| (*v).to_owned()).collect();
        let id = format!("{what:?} {library:?} {}", values.join(" "));
        let library = library.map(str::to_owned);
        let mut all = self.notices.borrow_mut();
        if !all.iter().any(|n| n.id == id) {
            all.push(Notice {
                id,
                what,
                library,
                values,
            });
        }
    }

    pub fn notices(&self) -> Vec<Notice> {
        self.notices.borrow().clone()
    }

    pub fn try_quick_keys(&self) -> ApiResult<()> {
        if !self.keys_tried.replace(true) {
            return Err(keys_refused(ErrorCode::AlreadyExists));
        }
        let mut all = self.notices.borrow_mut();
        all.retain(|n| n.what != NoticeKind::QuickKeysDoNotWork);
        Ok(())
    }

    pub fn dismiss(&self, id: &str) {
        self.notices.borrow_mut().retain(|n| n.id != id);
    }
}

/// The system did not let the session be erased.
pub fn session_stays() -> bool {
    word("account", "stuck")
}

fn keys_refused(code: ErrorCode) -> ApiError {
    let why = match code {
        ErrorCode::AlreadyExists => "HotKey already registered",
        _ => "RegisterEventHotKey failed",
    };
    ApiError::new(code)
        .field("shortcuts.quick_window")
        .detail(why)
}

/// What the system says when the settings change something outside the windows.
pub fn outside(old: &Settings, new: &Settings) -> ApiResult<()> {
    let keys = &new.shortcuts.quick_window;
    // As the program does it: the ones that did not work since the start are not a reason to refuse the rest.
    if *keys != old.shortcuts.quick_window {
        let usual = Settings::default().shortcuts.quick_window;
        if keys == "CmdOrCtrl+Alt+P" || (word("system", "keys") && *keys == usual) {
            return Err(keys_refused(ErrorCode::AlreadyExists));
        }
        if keys == "CmdOrCtrl+Alt+0" || is_of_every_program(keys) {
            return Err(keys_refused(ErrorCode::Invalid));
        }
    }
    if old.running == new.running {
        return Ok(());
    }
    let cannot = |field: &str| {
        Err(ApiError::new(ErrorCode::Unsupported)
            .field(field)
            .detail("asked for in the address of the demo"))
    };
    if word("system", "login") && new.running.open_at_login {
        return cannot("running.open_at_login");
    }
    if word("system", "tray") && new.running.keep_in_background {
        return cannot("running.keep_in_background");
    }
    Ok(())
}

/// A system where the keys of a program do not work from the others.
pub fn quick_command() -> Option<String> {
    word("system", "wayland").then(|| "larla --quick".into())
}

/// Going offline works, but it cannot be written.
pub fn forgets_offline() -> bool {
    word("system", "disk")
}

fn skipped(path: &str, reason: &str) -> SkippedFile {
    SkippedFile {
        path: path.into(),
        reason: reason.into(),
    }
}

/// The files of the folder of «My library» that cannot be used: `?folder=problems`.
pub fn problems(library: &str) -> Vec<SkippedFile> {
    if library != "personal" || !word("folder", "problems") {
        return Vec::new();
    }
    vec![
        skipped("prompts/carta-de-reclamacion.es.md", "not_text"),
        skipped("prompts/foto-del-escaparate.png", "not_known"),
        skipped(
            "skills/informe-de-ventas/ejemplos/ventas-de-todo-el-año.csv",
            "too_big",
        ),
        skipped("guides/lista-de-proveedores.odt", "not_known"),
    ]
}

fn left(library: &str, path: &str, reason: &str) -> LeftOut {
    LeftOut {
        library: library.into(),
        file: skipped(path, reason),
    }
}

pub fn saved(libraries: u32) -> BackupSaved {
    let mut left_out = Vec::new();
    if word("backup", "left") {
        left_out = vec![
            left("", "background.jpg", "too_big"),
            left(
                "Mi biblioteca",
                "prompts/notas-de-la-feria.es.md",
                "not_text",
            ),
            left(
                "Ventas",
                "skills/informe-de-ventas/plantilla-del-trimestre.xlsx",
                "link",
            ),
            left("Notas antiguas", "lib-0123456789abcdef", "damaged"),
            left("", "12", "too_many"),
        ];
    }
    BackupSaved {
        path: "/home/ana/Descargas/larla-backup.age".into(),
        libraries,
        left_out,
    }
}

pub fn restored(personal: LibraryInfo) -> BackupRestored {
    if word("backup", "nothing") {
        return BackupRestored::default();
    }
    let mut team = personal.clone();
    team.id = "lib-0123456789abcdef".into();
    team.kind = LibraryKind::Local;
    team.name = "Ventas (2)".into();
    team.items = 6;
    let mut done = BackupRestored {
        libraries: vec![personal, team],
        added: 3,
        was_shared: true,
        ..Default::default()
    };
    if word("backup", "beside") {
        done.beside = 2;
    }
    if word("backup", "left") {
        done.left_out = vec![
            left("Ventas (2)", "agents/Revisor.es.md", "same_name"),
            left("Ventas (2)", "../fuera.es.md", "unsafe_path"),
            left(
                "Ventas (2)",
                "skills/informe-de-ventas/macro.exe",
                "code_file",
            ),
            left("", concat!("settings", ".json"), "unreadable"),
        ];
    }
    done
}
