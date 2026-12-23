//! The few words that the system shows, not the interface: the menu beside the clock and the file dialogs.

use app_service::FileKind;
use library_core::Lang;

pub struct TrayWords {
    pub open: &'static str,
    pub quick: &'static str,
    pub quit: &'static str,
}

pub fn tray(lang: Lang) -> TrayWords {
    let (open, quick, quit) = match lang {
        Lang::En => ("Open", "Quick search", "Quit"),
        Lang::Es => ("Abrir", "Búsqueda rápida", "Salir"),
        Lang::PtBr => ("Abrir", "Busca rápida", "Sair"),
        Lang::Ja => ("開く", "クイック検索", "終了"),
    };
    TrayWords { open, quick, quit }
}

/// The title of the dialog that asks for files of a kind.
pub fn pick(lang: Lang, kind: FileKind) -> &'static str {
    match (kind, lang) {
        (FileKind::Theme, Lang::En) => "Choose a theme",
        (FileKind::Theme, Lang::Es) => "Elige un tema",
        (FileKind::Theme, Lang::PtBr) => "Escolha um tema",
        (FileKind::Theme, Lang::Ja) => "テーマを選択",
        (FileKind::Picture, Lang::En) => "Choose a picture",
        (FileKind::Picture, Lang::Es) => "Elige una imagen",
        (FileKind::Picture, Lang::PtBr) => "Escolha uma imagem",
        (FileKind::Picture, Lang::Ja) => "画像を選択",
        (FileKind::Backup, Lang::En) => "Choose a backup",
        (FileKind::Backup, Lang::Es) => "Elige una copia de seguridad",
        (FileKind::Backup, Lang::PtBr) => "Escolha uma cópia de segurança",
        (FileKind::Backup, Lang::Ja) => "バックアップを選択",
        (_, Lang::En) => "Choose files to import",
        (_, Lang::Es) => "Elige archivos para importar",
        (_, Lang::PtBr) => "Escolha arquivos para importar",
        (_, Lang::Ja) => "インポートするファイルを選択",
    }
}

pub fn pick_folder(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Choose a folder to import",
        Lang::Es => "Elige una carpeta para importar",
        Lang::PtBr => "Escolha uma pasta para importar",
        Lang::Ja => "インポートするフォルダーを選択",
    }
}

pub fn save(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Save as",
        Lang::Es => "Guardar como",
        Lang::PtBr => "Salvar como",
        Lang::Ja => "名前を付けて保存",
    }
}

/// How the dialog calls the files that it shows.
pub fn files(lang: Lang, kind: FileKind) -> &'static str {
    match (kind, lang) {
        (FileKind::Items, Lang::En) => "Markdown, text or ZIP",
        (FileKind::Items, Lang::Es) => "Markdown, texto o ZIP",
        (FileKind::Items, Lang::PtBr) => "Markdown, texto ou ZIP",
        (FileKind::Items, Lang::Ja) => "Markdown・テキスト・ZIP",
        (FileKind::Markdown, _) => "Markdown",
        (FileKind::Text, Lang::En) => "Text",
        (FileKind::Text, Lang::Es | Lang::PtBr) => "Texto",
        (FileKind::Text, Lang::Ja) => "テキスト",
        (FileKind::Zip, _) => "ZIP",
        (FileKind::Theme, Lang::En) => "Theme",
        (FileKind::Theme, Lang::Es | Lang::PtBr) => "Tema",
        (FileKind::Theme, Lang::Ja) => "テーマ",
        (FileKind::Picture, Lang::En) => "Pictures",
        (FileKind::Picture, Lang::Es) => "Imágenes",
        (FileKind::Picture, Lang::PtBr) => "Imagens",
        (FileKind::Picture, Lang::Ja) => "画像",
        (FileKind::Backup, Lang::En) => "Backup",
        (FileKind::Backup, Lang::Es) => "Copia de seguridad",
        (FileKind::Backup, Lang::PtBr) => "Cópia de segurança",
        (FileKind::Backup, Lang::Ja) => "バックアップ",
    }
}
