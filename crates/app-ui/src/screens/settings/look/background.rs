//! What is behind the panels: nothing, one of the drawings of the program or a picture of the person.

use app_shared::{ApiError, BackgroundKind, ErrorCode, GetBackground, PickBackground};
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::super::percent;
use super::sample::SampleWindow;
use super::{change_look, look_now};
use crate::i18n::t;
use crate::icons::{Glyph, Icon};
use crate::look::is_picture;
use crate::state::app;
use crate::theme::BACKGROUNDS;
use crate::transport::call;
use crate::ui::{Button, ErrorNotice, Group, Mood, Notice, Slider};

/// The blur goes from 0 to this; people see it from 0 to 100.
const MAX_BLUR: u16 = 40;

fn blur_to_percent(blur: u8) -> u16 {
    u16::from(blur) * 100 / MAX_BLUR
}

fn percent_to_blur(percent: u16) -> u8 {
    u8::try_from(percent.min(100) * MAX_BLUR / 100).unwrap_or_default()
}

#[component]
pub fn Backgrounds() -> impl IntoView {
    let app = app();
    let look = look_now();
    let kind = Memo::new(move |_| look.with(|l| l.background.kind));
    let drawn = Memo::new(move |_| look.with(|l| l.background.name.clone()));
    let error = RwSignal::new(None::<ApiError>);
    let busy = RwSignal::new(false);
    // The picture that the program keeps, if there is one: it stays there while another background is used.
    let picture = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        app.picture_version.track();
        spawn_local(async move {
            let kept = call(GetBackground {}).await.ok().flatten();
            let _ = picture.try_set(kept.filter(|p| is_picture(p)));
        });
    });

    let choose = move |kind: BackgroundKind, name: &str| {
        error.set(None);
        let name = name.to_owned();
        change_look(|l| {
            l.background.kind = kind;
            l.background.name = name;
        });
    };
    let pick = move || {
        if busy.get_untracked() {
            return;
        }
        error.set(None);
        busy.set(true);
        spawn_local(async move {
            let answer = call(PickBackground {}).await;
            if busy.try_set(false).is_some() {
                return; // The screen closed meanwhile.
            }
            match answer {
                Ok(Some(_)) => {
                    choose(BackgroundKind::Picture, "");
                    app.picture_changed();
                }
                Ok(None) => {}
                Err(e) => error.set(Some(e)),
            }
        });
    };
    let is_drawn = move |name: &'static str| {
        kind.get() == BackgroundKind::BuiltIn && drawn.with(|d| d == name)
    };

    view! {
        <Group title=t("settings.background") attr:data-setting="background">
            <Stage kind drawn />
            <div class="theme-grid paper-grid" role="group" aria-label=t("settings.background")>
                <button
                    type="button"
                    class="theme-card"
                    aria-pressed=move || (kind.get() == BackgroundKind::None).to_string()
                    on:click=move |_| choose(BackgroundKind::None, "")
                >
                    <span class="theme-sample paper" aria-hidden="true"></span>
                    <span class="theme-name">{t("settings.background_none")}</span>
                </button>
                <button
                    type="button"
                    class="theme-card"
                    aria-pressed=move || (kind.get() == BackgroundKind::Picture).to_string()
                    aria-busy=move || busy.get().then_some("true")
                    on:click=move |_| {
                        if picture.with_untracked(Option::is_some) { choose(BackgroundKind::Picture, "") } else { pick() }
                    }
                >
                    {move || match picture.get() {
                        Some(address) => {
                            view! {
                                <span class="theme-sample paper" aria-hidden="true">
                                    <img src=address alt="" />
                                </span>
                                <span class="theme-name">{t("settings.background_yours")}</span>
                            }
                                .into_any()
                        }
                        None => {
                            view! {
                                <span class="theme-sample paper paper-empty" aria-hidden="true">
                                    <Glyph icon=Icon::Pictures />
                                </span>
                                <span class="theme-name">{t("settings.background_pick")}</span>
                            }
                                .into_any()
                        }
                    }}
                </button>
                {BACKGROUNDS
                    .iter()
                    .map(|name| {
                        view! {
                            <button
                                type="button"
                                class="theme-card"
                                aria-pressed=move || is_drawn(name).to_string()
                                on:click=move |_| choose(BackgroundKind::BuiltIn, name)
                            >
                                <span class="theme-sample paper" aria-hidden="true">
                                    <span class=format!("paper-drawing paper-{name}")></span>
                                </span>
                                <span class="theme-name">{t(&format!("settings.background_{name}"))}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            {move || error.get().map(|e| view! { <div class="group-notice"><PictureError error=e /></div> })}
            <Show when=move || kind.get() != BackgroundKind::None>
                <div class="row">
                    <Slider
                        label=t("settings.see_through")
                        value=move || look.with(|l| u16::from(l.background.see_through))
                        on_change=|value: u16| {
                            change_look(|l| l.background.see_through = u8::try_from(value).unwrap_or_default())
                        }
                        min=0
                        max=60
                        step=5
                        unit=percent()
                    />
                </div>
            </Show>
            <Show when=move || kind.get() == BackgroundKind::Picture>
                <div class="row">
                    <Slider
                        label=t("settings.blur")
                        value=move || look.with(|l| blur_to_percent(l.background.blur))
                        on_change=|value: u16| change_look(|l| l.background.blur = percent_to_blur(value))
                        min=0
                        max=100
                        step=5
                        unit=percent()
                    />
                </div>
                <div class="row">
                    <Button icon=Icon::Pictures busy on_press=pick>
                        {t("settings.background_change")}
                    </Button>
                </div>
            </Show>
        </Group>
    }
}

/// The background with two panels over it. In the window itself only its edges are seen, so how it is and whether it
/// lets read would be hard to judge.
#[component]
fn Stage(kind: Memo<BackgroundKind>, drawn: Memo<String>) -> impl IntoView {
    let paper = move || match kind.get() {
        BackgroundKind::None => "",
        BackgroundKind::Picture => "paper-photo",
        // The same that the window does with a name that it does not know: the first one.
        BackgroundKind::BuiltIn => BACKGROUNDS
            .iter()
            .find(|b| drawn.with(|d| d == *b))
            .unwrap_or(&BACKGROUNDS[0]),
    };
    view! {
        <Show when=move || kind.get() != BackgroundKind::None>
            <div class="stage" aria-hidden="true">
                <span class=move || {
                    let paper = paper();
                    if paper.starts_with("paper") { format!("stage-paper {paper}") } else { format!("stage-paper paper-{paper}") }
                }></span>
                <span class="sample stage-window">
                    <SampleWindow />
                </span>
            </div>
        </Show>
    }
}

#[component]
fn PictureError(error: ApiError) -> impl IntoView {
    let said = match error.code {
        ErrorCode::Invalid => "settings.background_not_one",
        ErrorCode::TooBig => "settings.background_too_big",
        _ => return view! { <ErrorNotice error /> }.into_any(),
    };
    view! {
        <Notice mood=Mood::Bad icon=Icon::Warning>
            <p>{t(said)}</p>
        </Notice>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_blur_that_is_seen_is_the_one_that_is_kept() {
        for percent in (0..=100).step_by(5) {
            assert_eq!(blur_to_percent(percent_to_blur(percent)), percent);
        }
        assert_eq!(percent_to_blur(100), 40);
        assert_eq!(percent_to_blur(400), 40);
    }
}
