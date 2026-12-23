//! Before a library leaves: the texts that an AI wrote and nobody has read, which stop it until the person decides about
//! each one, and what may be there on purpose, which stops nothing.

use app_shared::*;
use leptos::prelude::*;
use library_core::Lang;

use super::super::look::ToLookAt;
use super::{Failed, Fields, Sending, Step, Work, last_button, short};
use crate::dom;
use crate::i18n::{self, t, tf, tn};
use crate::icons::{Glyph, Icon, of_kind};
use crate::ui::offline::{OfflineNote, is_offline};
use crate::ui::*;

/// How many texts are seen before asking for the rest.
pub const FIRST: usize = 6;

const BY_AI: &str = "written_by_ai";

/// A text that an AI wrote and nobody has read.
#[derive(Clone, Debug, PartialEq)]
pub struct Unread {
    /// Of this exact text (`allow_id`).
    pub id: String,
    pub item: ItemRef,
    pub title: String,
    pub lang: Option<Lang>,
    /// The same item has others, in other languages.
    pub one_of_several: bool,
}

pub fn unread(found: &[Blocked]) -> Vec<Unread> {
    let mut all: Vec<Unread> = found
        .iter()
        .filter(|one| one.finding.code == BY_AI)
        .filter_map(|one| {
            Some(Unread {
                id: one.allow_id.clone(),
                item: one.item.clone()?,
                title: one.title.clone(),
                lang: one.finding.values.first().and_then(|l| l.parse().ok()),
                one_of_several: false,
            })
        })
        .collect();
    for at in 0..all.len() {
        let same = all.iter().filter(|t| t.item == all[at].item).count();
        all[at].one_of_several = same > 1;
    }
    all
}

/// The next text that waits: from the one after `at` to the last, and then from the first.
pub fn next_unread(
    all: &[Unread],
    at: Option<usize>,
    decided: impl Fn(&str) -> bool,
) -> Option<usize> {
    let start = at.map_or(0, |at| at + 1);
    (start..all.len())
        .chain(0..start.min(all.len()))
        .filter(|n| Some(*n) != at)
        .find(|n| !decided(&all[*n].id))
}

/// The keyboard goes on in that text of the list.
pub fn go_to_text(at: usize) {
    dom::go_on_at("dialog[open] .ai-look-line", at);
}

#[component]
pub fn Look(work: Work) -> impl IntoView {
    // Looking again can fail, or find a key: both are said, and solved, in the first step.
    Effect::new(move |_| {
        if work.stopped() {
            work.step.set(Step::Choose);
        }
    });
    let texts = Memo::new(move |_| work.unread());
    let waiting = Memo::new(move |_| {
        texts.with(|all| all.iter().filter(|t| !work.is_decided(&t.id)).count() as u32)
    });
    let seen = work.seen.get_untracked();
    let share_it = last_button(&short(&work.here.now(i18n::library_name)), seen);
    let read_next = move || {
        let next = untrack(|| {
            texts.with(|all| {
                next_unread(all, None, |id| work.is_decided(id)).map(|n| all[n].id.clone())
            })
        });
        if let Some(id) = next {
            work.step.set(Step::Read(id));
        }
    };
    let not_yet = tf(
        "sharing.not_shared",
        &[("name", &work.here.now(i18n::library_name))],
    );
    view! {
        <DialogBody>
            {move || {
                (work.more.get() && waiting.get() > 0)
                    .then(|| {
                        view! {
                            <Notice icon=Icon::Ai urgent=true title=not_yet.clone()>
                                <p>{t("sharing.ai_more")}</p>
                            </Notice>
                        }
                    })
            }}
            <Fields work>
                <ByAi work texts waiting />
                <Others work public=seen == Visibility::Public />
            </Fields>
            <OfflineNote text=t("sharing.offline_share") />
            <Failed work />
            {move || work.busy.get().then(|| view! { <Sending /> })}
        </DialogBody>
        <DialogActions>
            <Button on_press=move || {
                if work.busy.get_untracked() {
                    return work.on_close.run(());
                }
                work.error.set(None);
                work.step.set(Step::Choose);
            }>{move || t(if work.busy.get() { "common.close" } else { "common.back" })}</Button>
            {move || {
                let (left, share_it) = (waiting.get(), share_it.clone());
                if left > 0 {
                    return view! {
                        <Button tone=Tone::Primary on_press=read_next>
                            {tn("sharing.ai_read_left", left)}
                        </Button>
                    }
                        .into_any();
                }
                view! {
                    <Button
                        tone=Tone::Primary
                        class="btn-long"
                        busy=work.busy
                        disabled=move || is_offline()
                        on_press=move || work.share()
                    >
                        {share_it}
                    </Button>
                }
                    .into_any()
            }}
        </DialogActions>
    }
}

/// The texts of an AI: each one can be read here, or given for good.
#[component]
fn ByAi(work: Work, texts: Memo<Vec<Unread>>, waiting: Memo<u32>) -> impl IntoView {
    let whole = work.whole;
    // Only what is marked here can be unmarked here: what was read is already the person's.
    let marked = Memo::new(move |_| {
        texts.with(|all| {
            work.allowed
                .with(|ids| all.iter().filter(|t| ids.contains(&t.id)).count())
        })
    });
    let ids =
        move || texts.with_untracked(|all| all.iter().map(|t| t.id.clone()).collect::<Vec<_>>());
    let mark_rest = move || {
        let rest: Vec<String> = untrack(|| {
            ids()
                .into_iter()
                .filter(|id| !work.is_decided(id))
                .collect()
        });
        work.allowed.update(|all| all.extend(rest));
    };
    let unmark = move || {
        let ids = ids();
        work.allowed
            .update(|all| all.retain(|id| !ids.contains(id)));
    };
    move || {
        let all = texts.get();
        let count = all.len();
        if count == 0 {
            return None;
        }
        let shown = if whole.get() || count <= FIRST + 1 {
            count
        } else {
            FIRST
        };
        Some(view! {
            <div class="look-head" tabindex="-1">
                <h3>
                    {move || match waiting.get() {
                        0 => t("sharing.ai_decided"),
                        left => tn("sharing.ai_title", left),
                    }}
                </h3>
                {move || {
                    let left = waiting.get();
                    (left > 0).then(|| view! { <p>{tn("sharing.ai_text", left)}</p> })
                }}
            </div>
            <div class="ai-look">
                <ul class="to-look">
                    {all.into_iter().take(shown).map(|text| view! { <Line work text /> }).collect_view()}
                </ul>
                <div class="ai-look-more">
                    {(shown < count)
                        .then(|| {
                            view! {
                                <Button
                                    tone=Tone::Quiet
                                    on_press=move || {
                                        whole.set(true);
                                        go_to_text(shown);
                                    }
                                >
                                    {tn("sharing.deleted_more", (count - shown) as u32)}
                                </Button>
                            }
                        })}
                    {move || {
                        let left = waiting.get();
                        if left > 1 {
                            view! {
                                <Button tone=Tone::Quiet on_press=mark_rest>
                                    {tn("sharing.ai_all", left)}
                                </Button>
                            }
                                .into_any()
                        } else if left == 0 && marked.get() > 1 {
                            view! {
                                <Button tone=Tone::Quiet on_press=unmark>
                                    {t("sharing.ai_none")}
                                </Button>
                            }
                                .into_any()
                        } else {
                            ().into_any()
                        }
                    }}
                </div>
            </div>
        })
    }
}

#[component]
fn Line(work: Work, text: Unread) -> impl IntoView {
    let Unread {
        id,
        item,
        title,
        lang,
        one_of_several,
    } = text;
    let read = {
        let id = id.clone();
        Memo::new(move |_| work.read.with(|all| all.contains(&id)))
    };
    let (open, same) = (id.clone(), id.clone());
    let about = title.clone();
    let on = Signal::derive(move || work.allowed.with(|all| all.contains(&same)));
    let mark = Callback::new(move |(yes,): (bool,)| {
        work.allowed.update(|all| {
            all.retain(|other| *other != id);
            if yes {
                all.push(id.clone());
            }
        })
    });
    view! {
        <li class="ai-look-line">
            <Glyph icon=of_kind(item.path.kind) />
            <span class="ai-look-text">
                <button
                    type="button"
                    class="link-btn blocked-title"
                    lang=lang.map(|l| l.as_str())
                    on:click=move |_| work.step.set(Step::Read(open.clone()))
                >
                    {title}
                </button>
                {lang
                    .filter(|_| one_of_several)
                    .map(|lang| view! { <span class="blocked-what">{i18n::lang_name(lang)}</span> })}
            </span>
            {move || {
                let about = about.clone();
                if read.get() {
                    view! {
                        <span class="ai-look-read">
                            <Glyph icon=Icon::Check />
                            {t("sharing.ai_read")}
                        </span>
                    }
                        .into_any()
                } else {
                    view! { <Checkbox label=t("item.by_ai_fine") about on on_change=mark /> }.into_any()
                }
            }}
        </li>
    }
}

/// What may be there on purpose, and what the others will not know of where a text comes from.
#[component]
fn Others(work: Work, public: bool) -> impl IntoView {
    let of = move |personal: bool| {
        let mut all = work.to_look_at();
        all.retain(|one| {
            one.finding.code != BY_AI && (one.finding.code == "personal_data") == personal
        });
        all
    };
    let personal = Memo::new(move |_| of(true));
    let origins = Memo::new(move |_| of(false));
    view! {
        {move || {
            let found = personal.get();
            let text = t(if public { "sharing.look_public" } else { "sharing.look_private" });
            (!found.is_empty())
                .then(|| {
                    view! {
                        <div class="look-head" tabindex="-1">
                            <h3>{t("sharing.look_title")}</h3>
                            <p>{text}</p>
                        </div>
                        <ToLookAt found />
                    }
                })
        }}
        {move || {
            let found = origins.get();
            (!found.is_empty())
                .then(|| {
                    view! {
                        <div class="look-head" tabindex="-1">
                            <h3>{t("sharing.look_origins")}</h3>
                            <p>{t("sharing.look_origins_text")}</p>
                        </div>
                        <ToLookAt found />
                    }
                })
        }}
        {move || {
            (personal.with(|p| !p.is_empty()) || origins.with(|o| !o.is_empty()))
                .then(|| view! { <p class="muted">{t("sharing.look_kept")}</p> })
        }}
    }
}

#[cfg(test)]
mod tests {
    use library_core::checks::{Finding, Severity};
    use library_core::{ItemKind, ItemPath};

    use super::*;

    fn found(slug: &str, code: &str, lang: &str) -> Blocked {
        Blocked {
            item: Some(ItemRef {
                library: "l".into(),
                path: ItemPath {
                    kind: ItemKind::Prompt,
                    slug: slug.into(),
                },
            }),
            title: slug.into(),
            finding: Finding {
                code: code.into(),
                severity: Severity::Warning,
                field: None,
                excerpt: None,
                values: vec![lang.into()],
                blocks_sharing: false,
                more: 0,
            },
            allow_id: format!("{slug}-{lang}"),
        }
    }

    #[test]
    fn only_the_texts_of_an_ai_wait_for_the_person() {
        let all = unread(&[
            found("a", BY_AI, "es"),
            found("b", "personal_data", "email"),
            found("a", BY_AI, "en"),
            found("c", BY_AI, "es"),
        ]);
        let ids: Vec<&str> = all.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["a-es", "a-en", "c-es"]);
        assert_eq!(all[0].lang, Some(Lang::Es));
        // The same title twice needs its language beside it.
        assert!(all[0].one_of_several && all[1].one_of_several && !all[2].one_of_several);
    }

    #[test]
    fn reading_goes_on_with_the_next_one_that_waits() {
        let all = unread(&["a", "b", "c", "d"].map(|slug| found(slug, BY_AI, "es")));
        let next = |at, decided: &[&str]| {
            next_unread(&all, at, |id| decided.contains(&id.trim_end_matches("-es")))
        };
        assert_eq!(next(None, &[]), Some(0));
        assert_eq!(next(Some(0), &["b"]), Some(2));
        assert_eq!(next(Some(3), &["a", "d"]), Some(1), "it goes round");
        assert_eq!(next(Some(1), &["a", "c", "d"]), None, "there is no other");
        assert_eq!(next(None, &["a", "b", "c", "d"]), None);
    }
}
