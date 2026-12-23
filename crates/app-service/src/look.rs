//! Settings, themes and the picture behind the windows.

use std::io::Cursor;

use app_shared::*;
use library_core::manifest::is_color;
use library_core::safety::for_a_list;

use crate::error::{disk, fail, invalid};
use crate::home::joined;
use crate::state::{Home, SETTINGS, Understood};
use crate::system::FileKind;
use crate::{Service, lock};

const MAX_PICTURE: u64 = 40 * 1024 * 1024;
const MAX_THEME: u64 = 64 * 1024;
const MAX_THEMES: usize = 50;
/// The longest side of the copy that is kept: enough for a 4K screen without filling the memory.
const PICTURE_SIDE: u32 = 2560;
const MAX_NAME: usize = 80;
const MAX_ID: usize = 64;
/// The longest shortcut has four modifiers and a key.
const MAX_KEYS: usize = 60;

/// Puts every value inside its limits. The settings can come from a file that somebody edited by hand.
pub(crate) fn sound(mut s: Settings) -> Settings {
    s.look.text_size = s.look.text_size.clamp(80, 160);
    s.look.background.blur = s.look.background.blur.min(40);
    s.look.background.see_through = s.look.background.see_through.min(60);
    s.look.accent = s.look.accent.filter(|c| is_color(c));
    if s.look.theme.len() > MAX_ID {
        s.look.theme = Look::default().theme;
    }
    if s.look.background.name.len() > MAX_ID {
        s.look.background = Background::default();
    }
    for theme in &mut s.look.custom_themes {
        theme.name = for_a_list(&theme.name);
    }
    s.look.custom_themes.retain(is_theme);
    s.look.custom_themes.truncate(MAX_THEMES);
    s.layout.sidebar_width = s.layout.sidebar_width.clamp(180, 480);
    s.layout.list_width = s.layout.list_width.clamp(260, 800);
    // A newer version can bring blocks that the file does not name: they appear at the end.
    let default = Layout::default();
    for block in default.sidebar {
        if !s.layout.sidebar.iter().any(|b| b.what == block.what) {
            s.layout.sidebar.push(block);
        }
    }
    for block in default.home {
        if !s.layout.home.iter().any(|b| b.what == block.what) {
            s.layout.home.push(block);
        }
    }
    once_each(&mut s.layout.sidebar, |b| b.what);
    once_each(&mut s.layout.home, |b| b.what);
    once_each(&mut s.layout.hidden_kinds, |kind| *kind);
    let usual = Shortcuts::default();
    for (keys, usual) in [
        (&mut s.shortcuts.quick_window, usual.quick_window),
        (&mut s.shortcuts.search, usual.search),
        (&mut s.shortcuts.new_item, usual.new_item),
        (&mut s.shortcuts.copy, usual.copy),
    ] {
        if keys.len() > MAX_KEYS {
            *keys = usual;
        }
    }
    s.author_name = s
        .author_name
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_NAME)
        .collect();
    s
}

/// Leaves only the first of the ones that are the same.
pub(crate) fn once_each<T, K: PartialEq>(list: &mut Vec<T>, what: impl Fn(&T) -> K) {
    let mut seen = Vec::new();
    list.retain(|one| {
        let is_new = !seen.contains(&what(one));
        if is_new {
            seen.push(what(one));
        }
        is_new
    });
}

/// The settings of the file, and whether what could not be read matters: then nobody knows if the person had chosen to
/// work without internet, and it is safer to think that they had.
pub(crate) fn read(home: &Home) -> (Settings, bool) {
    let (mut settings, damaged) = match home.read::<Settings>(SETTINGS) {
        Ok((s, Understood::Missing | Understood::Whole)) => (s, false),
        Ok((s, Understood::Except(lost))) => {
            let unknown = |place: &String| place == "privacy" || place == "privacy/offline";
            (s, lost.iter().any(unknown))
        }
        Ok((s, Understood::Nothing)) => (s, true),
        Err(_) => (Settings::default(), true),
    };
    settings.privacy.offline |= damaged;
    (sound(settings), damaged)
}

/// A theme holds only names and colours: nothing in it can load or run anything.
fn is_theme(t: &Theme) -> bool {
    let p = |p: &Palette| {
        [
            &p.ground,
            &p.surface,
            &p.raised,
            &p.line,
            &p.text,
            &p.muted,
            &p.accent,
            &p.on_accent,
            &p.good,
            &p.warn,
            &p.bad,
        ]
        .into_iter()
        .all(|c| is_color(c))
    };
    let id = !t.id.is_empty()
        && t.id.len() <= 64
        && t.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    let name = !t.name.trim().is_empty()
        && t.name.chars().count() <= 60
        && !t.name.chars().any(char::is_control);
    id && name && p(&t.light) && p(&t.dark)
}

impl Service {
    pub(crate) fn change_settings(&self, new: Settings) -> ApiResult<Settings> {
        let mut new = sound(new);
        // The connector can only see libraries that exist, and write in one that is only on this computer.
        new.ai = self.sound_ai_access(new.ai)?;
        let old = self.settings();
        // First it is cut and then it is written: a full disk must not leave the network on.
        if new.privacy.offline {
            self.cut(true);
        }
        match self.keep_settings(&old, &new) {
            Ok(kept) => {
                self.cut(kept.privacy.offline);
                *lock(&self.settings) = kept.clone();
                if old.shortcuts.quick_window != new.shortcuts.quick_window {
                    // The system accepted the new ones.
                    self.forget_notices(NoticeKind::QuickKeysDoNotWork);
                }
                self.system.changed(Changed::Settings);
                Ok(kept)
            }
            Err(e) if new.privacy.offline && !old.privacy.offline => {
                lock(&self.settings).privacy.offline = true;
                self.system.changed(Changed::Settings);
                let why = e.detail.clone().unwrap_or_default();
                let field = e.field.clone().unwrap_or_else(|| "offline".into());
                Err(e.field(field).detail(format!(
                    "it is offline, but it will not be remembered: {why}"
                )))
            }
            Err(e) => Err(e),
        }
    }

    /// Writes only what the person changed, on what the file says now: another window can have changed the rest.
    fn keep_settings(&self, old: &Settings, new: &Settings) -> ApiResult<Settings> {
        if old.shortcuts != new.shortcuts || old.running != new.running {
            self.system.apply(new)?;
        }
        let json = |s: &Settings| serde_json::to_value(s).map_err(|e| fail(ErrorCode::Internal, e));
        let (before, after) = (json(old)?, json(new)?);
        let (kept, ()) = self.home.change(SETTINGS, old, |now| {
            let all = joined(&before, &after, json(now)?);
            let all: Settings =
                serde_json::from_value(all).map_err(|e| fail(ErrorCode::Internal, e))?;
            *now = sound(all);
            now.privacy.offline |= new.privacy.offline;
            Ok(())
        })?;
        Ok(kept)
    }

    pub(crate) fn choose_background(&self) -> ApiResult<Option<String>> {
        let Some(path) = self
            .system
            .pick_files(FileKind::Picture, false)?
            .into_iter()
            .next()
        else {
            return Ok(None);
        };
        if std::fs::metadata(&path).map_err(disk)?.len() > MAX_PICTURE {
            return Err(ErrorCode::TooBig.into());
        }
        self.keep_picture(&std::fs::read(&path).map_err(disk)?)?;
        self.background()
    }

    pub(crate) fn keep_picture(&self, bytes: &[u8]) -> ApiResult<()> {
        library_store::write_file(&self.home.background(), &shrink(bytes)?)
            .map_err(crate::error::store)
    }

    pub(crate) fn background(&self) -> ApiResult<Option<String>> {
        match std::fs::read(self.home.background()) {
            Ok(bytes) => Ok(Some(format!("data:image/jpeg;base64,{}", base64(&bytes)))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(disk(e)),
        }
    }

    pub(crate) fn theme_out(&self, theme: Theme) -> ApiResult<Option<SavedFile>> {
        if !is_theme(&theme) {
            return Err(invalid("theme"));
        }
        let name = format!("{}.json", library_core::place::slug_from(&theme.name));
        let text =
            serde_json::to_string_pretty(&theme).map_err(|e| fail(ErrorCode::Internal, e))?;
        self.write_where_asked(&name, FileKind::Theme, text.as_bytes())
    }

    pub(crate) fn theme_in(&self) -> ApiResult<Option<Theme>> {
        let Some(path) = self
            .system
            .pick_files(FileKind::Theme, false)?
            .into_iter()
            .next()
        else {
            return Ok(None);
        };
        if std::fs::metadata(&path).map_err(disk)?.len() > MAX_THEME {
            return Err(ErrorCode::TooBig.into());
        }
        let mut theme: Theme = serde_json::from_slice(&std::fs::read(&path).map_err(disk)?)
            .map_err(|_| invalid("theme"))?;
        theme.name = for_a_list(&theme.name);
        if is_theme(&theme) {
            Ok(Some(theme))
        } else {
            Err(invalid("theme"))
        }
    }

    /// Asks where to save and writes the file.
    pub(crate) fn write_where_asked(
        &self,
        name: &str,
        kind: FileKind,
        bytes: &[u8],
    ) -> ApiResult<Option<SavedFile>> {
        let Some(path) = self.system.save_as(name, kind)? else {
            return Ok(None);
        };
        library_store::write_file(&path, bytes).map_err(crate::error::store)?;
        Ok(Some(SavedFile {
            path: path.display().to_string(),
            left_out: 0,
        }))
    }
}

/// A smaller copy. Making it again also leaves out what cameras hide in photos, such as the place where they were taken.
fn shrink(bytes: &[u8]) -> ApiResult<Vec<u8>> {
    let bad = |e: image::ImageError| match e {
        image::ImageError::Limits(_) => fail(ErrorCode::TooBig, e),
        _ => ApiError::new(ErrorCode::Invalid)
            .field("picture")
            .detail(e.to_string()),
    };
    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(disk)?;
    // Other crates turn on more formats in some systems.
    use image::ImageFormat::{Jpeg, Png, WebP};
    if !matches!(reader.format(), Some(Jpeg | Png | WebP)) {
        return Err(invalid("picture"));
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(20_000);
    limits.max_image_height = Some(20_000);
    limits.max_alloc = Some(512 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(bad)?;
    let turned = image::ImageDecoder::orientation(&mut decoder)
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut picture = image::DynamicImage::from_decoder(decoder).map_err(bad)?;
    picture.apply_orientation(turned);
    if picture.width().max(picture.height()) > PICTURE_SIDE {
        picture = picture.resize(
            PICTURE_SIDE,
            PICTURE_SIDE,
            image::imageops::FilterType::Triangle,
        );
    }
    let mut out = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85);
    picture.to_rgb8().write_with_encoder(encoder).map_err(bad)?;
    Ok(out)
}

fn base64(bytes: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}
