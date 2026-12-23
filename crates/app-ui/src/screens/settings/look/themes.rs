//! The themes: those of the program and those of the person, who can make them, save them as a file and bring them.

use app_shared::{ApiError, ErrorCode, ExportTheme, ImportTheme, Look, Theme};
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::{change_look, look_now};
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::state::app;
use crate::theme::{built_in_themes, safe_color, theme_of};
use crate::transport::call;
use crate::ui::{Button, ErrorNotice, Group, Menu, MenuItem, Tone};

/// As many as the program keeps.
const MAX_THEMES: usize = 50;
/// As long as the program accepts the name of one.
pub const MAX_NAME: usize = 60;

/// The name of a theme: those of the program are translated; those of the person are called as they called them.
pub fn theme_name(theme: &Theme) -> String {
    i18n::maybe(&format!("settings.theme_{}", theme.id)).unwrap_or_else(|| theme.name.clone())
}

/// `wanted` or, if one is already called like that, `wanted 2`, `wanted 3`…
fn free_name(wanted: &str, taken: &[Theme]) -> String {
    let free = |name: &str| taken.iter().all(|t| t.name != name);
    if free(wanted) {
        return wanted.to_owned();
    }
    (2..=taken.len() + 2)
        .map(|n| format!("{wanted} {n}"))
        .find(|name| free(name))
        .unwrap_or_else(|| wanted.to_owned())
}

/// Puts a theme among those of the person and wears it. One that is already there is only worn. `new_id` is used when
/// its identifier belongs to a different one.
fn wear(look: &mut Look, mut theme: Theme, new_id: String) {
    let already = look.custom_themes.contains(&theme);
    if !already {
        let taken = |t: &Theme| t.id == theme.id;
        if built_in_themes().iter().any(taken) || look.custom_themes.iter().any(taken) {
            theme.id = new_id;
        }
        look.custom_themes.push(theme.clone());
    }
    look.theme = theme.id;
    // An accent chosen apart would hide the one of the theme.
    look.accent = None;
}

/// It has to be different in every computer: themes travel in files.
fn new_id() -> String {
    let part = || {
        format!(
            "{:06x}",
            (js_sys::Math::random() * f64::from(0x0100_0000)) as u32
        )
    };
    format!("mine-{}{}", part(), part())
}

fn is_mine(look: &Look) -> bool {
    look.custom_themes.iter().any(|t| t.id == look.theme)
}

/// The cards of the themes. The first steps use them too.
#[component]
pub fn ThemeGrid() -> impl IntoView {
    let look = look_now();
    let current = Memo::new(move |_| theme_of(&look.get()).id);
    let mine = Memo::new(move |_| look.with(|l| l.custom_themes.clone()));
    let dark = Memo::new(|_| app().is_dark());
    let card = move |theme: Theme| {
        let (id, same) = (theme.id.clone(), theme.id.clone());
        let palette = StoredValue::new((theme.light.clone(), theme.dark.clone()));
        let paint = move |part: fn(&app_shared::Palette) -> &String| {
            palette.with_value(|(light, night)| {
                safe_color(part(if dark.get() { night } else { light })).unwrap_or_default()
            })
        };
        view! {
            <button
                type="button"
                class="theme-card"
                aria-pressed=move || (current.get() == same).to_string()
                on:click=move |_| change_look(|l| l.theme = id.clone())
            >
                <span
                    class="theme-sample"
                    aria-hidden="true"
                    style:--s-ground=move || paint(|p| &p.ground)
                    style:--s-surface=move || paint(|p| &p.surface)
                    style:--s-text=move || paint(|p| &p.text)
                    style:--s-line=move || paint(|p| &p.line)
                    style:--s-accent=move || paint(|p| &p.accent)
                >
                    <span class="theme-side"></span>
                    <span class="theme-page">
                        <i></i>
                        <i></i>
                        <i class="theme-accent"></i>
                    </span>
                </span>
                <span class="theme-name">{theme_name(&theme)}</span>
            </button>
        }
    };
    view! {
        <div class="theme-grid" role="group" aria-label=t("settings.theme")>
            {built_in_themes().into_iter().map(card).collect_view()}
            {move || mine.get().into_iter().map(card).collect_view()}
        </div>
    }
}

/// The themes with what can be done with them.
#[component]
pub fn Themes(editing: RwSignal<Option<String>>) -> impl IntoView {
    let app = app();
    let look = look_now();
    let error = RwSignal::new(None::<ApiError>);
    let mine = Memo::new(move |_| look.with(is_mine));
    let current = Memo::new(move |_| look.with(theme_of));
    let full = move || {
        let full = look.with_untracked(|l| l.custom_themes.len() >= MAX_THEMES);
        if full {
            app.toasts.info(t("settings.theme_too_many"));
        }
        full
    };

    let create = move || {
        if full() {
            return;
        }
        let id = new_id();
        let mut theme = current.get_untracked();
        theme.name = look.with_untracked(|l| {
            let wanted = if is_mine(l) {
                theme.name.clone()
            } else {
                t("settings.own_theme")
            };
            free_name(&wanted, &l.custom_themes)
        });
        theme.id.clone_from(&id);
        // The accent that is being worn is part of what the person sees and wants to start from.
        if let Some(accent) = look.with_untracked(|l| l.accent.clone()) {
            for palette in [&mut theme.light, &mut theme.dark] {
                *palette = super::palette::with_accent(palette, &accent);
            }
        }
        change_look(|l| wear(l, theme, id.clone()));
        editing.set(Some(id));
    };
    let bring = move || {
        if full() {
            return;
        }
        error.set(None);
        spawn_local(async move {
            match call(ImportTheme {}).await {
                Ok(Some(theme)) => {
                    app.toasts
                        .done(tf("settings.theme_brought", &[("name", &theme.name)]));
                    change_look(|l| wear(l, theme, new_id()));
                }
                Ok(None) => {}
                Err(e) => {
                    let _ = error.try_set(Some(e));
                }
            }
        });
    };

    view! {
        <Group title=t("settings.theme") attr:data-setting="theme">
            <ThemeGrid />
            {move || {
                error
                    .get()
                    .map(|e| {
                        // «Something is wrong, check what you wrote» would not help: nobody wrote anything.
                        let shown = if e.code == ErrorCode::Invalid || e.code == ErrorCode::BadRequest {
                            view! {
                                <crate::ui::Notice mood=crate::ui::Mood::Warn>
                                    <p>{t("settings.theme_not_one")}</p>
                                </crate::ui::Notice>
                            }
                                .into_any()
                        } else {
                            view! { <ErrorNotice error=e /> }.into_any()
                        };
                        view! { <div class="group-notice" role="alert">{shown}</div> }
                    })
            }}
            <div class="row theme-actions" data-setting="own_theme">
                {move || {
                    mine.get()
                        .then(|| {
                            view! {
                                <Button
                                    class="edit-theme"
                                    icon=Icon::Edit
                                    on_press=move || editing.set(Some(current.get_untracked().id))
                                >
                                    {t("settings.theme_edit")}
                                </Button>
                                <Menu
                                    label=t("settings.theme_more")
                                    icon=Icon::More
                                    icon_only=true
                                    items=move || {
                                        let theme = current.get_untracked();
                                        let gone = theme.clone();
                                        vec![
                                            MenuItem::new(Icon::Export, t("settings.theme_export"), move || export(theme.clone())),
                                            MenuItem::new(Icon::Copy, t("settings.theme_copy"), create),
                                            MenuItem::new(Icon::Trash, t("settings.theme_delete"), move || delete(gone.clone()))
                                                .danger()
                                                .apart(),
                                        ]
                                    }
                                />
                            }
                        })
                }}
                <Show when=move || !mine.get()>
                    <Button icon=Icon::Plus on_press=create>
                        {t("settings.theme_create")}
                    </Button>
                </Show>
                <Button tone=Tone::Quiet icon=Icon::Import on_press=bring>
                    {t("settings.theme_import")}
                </Button>
            </div>
        </Group>
    }
}

/// Saves a theme as a file, to give it to somebody.
pub fn export(theme: Theme) {
    app().run_then(ExportTheme { theme }, |saved| {
        if let Some(file) = saved {
            app()
                .toasts
                .done(tf("settings.theme_exported", &[("path", &file.path)]));
        }
    });
}

/// Deletes a theme of the person. The notice brings it back, in its place and worn if it was.
pub fn delete(theme: Theme) {
    let app = app();
    let (at, worn) = app.settings.with_untracked(|s| {
        let themes = &s.look.custom_themes;
        (
            themes.iter().position(|t| t.id == theme.id),
            s.look.theme.clone(),
        )
    });
    let Some(at) = at else { return };
    change_look(|l| {
        l.custom_themes.retain(|t| t.id != theme.id);
        if l.theme == theme.id {
            l.theme = Look::default().theme;
        }
    });
    let said = tf("settings.theme_deleted", &[("name", &theme.name)]);
    app.toasts.done_with(said, t("common.undo"), move || {
        let (theme, worn) = (theme.clone(), worn.clone());
        change_look(|l| {
            let at = at.min(l.custom_themes.len());
            l.custom_themes.insert(at, theme);
            l.theme = worn;
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme(id: &str, name: &str) -> Theme {
        Theme {
            id: id.into(),
            name: name.into(),
            ..built_in_themes().swap_remove(3)
        }
    }

    #[test]
    fn a_name_that_is_taken_gets_a_number() {
        let taken = [
            theme("a", "Mine"),
            theme("b", "Mine 2"),
            theme("c", "Other"),
        ];
        assert_eq!(free_name("New", &taken), "New");
        assert_eq!(free_name("Mine", &taken), "Mine 3");
        assert_eq!(free_name("Mine", &[]), "Mine");
    }

    #[test]
    fn a_theme_from_outside_never_takes_the_place_of_another() {
        let mut look = Look {
            custom_themes: vec![theme("a", "Mine")],
            accent: Some("#ff0000".into()),
            ..Look::default()
        };
        wear(&mut look, theme("a", "Somebody else’s"), "new".into());
        assert_eq!(look.custom_themes.len(), 2);
        assert_eq!((look.theme.as_str(), look.accent.as_deref()), ("new", None));
        wear(&mut look, theme("default", "Fake"), "new-2".into());
        assert_eq!(look.theme, "new-2");
        // The same file again adds nothing.
        wear(&mut look, theme("a", "Mine"), "new-3".into());
        assert_eq!(look.custom_themes.len(), 3);
        assert_eq!(look.theme, "a");
    }
}
