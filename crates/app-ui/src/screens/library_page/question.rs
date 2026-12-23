//! The program stopped to ask: something in the shared library is not as this person knew it. Nothing is brought or sent
//! until they answer, and the prudent answer is always «not now».

use app_shared::*;
use leptos::prelude::*;

use super::{Here, Sheet};
use crate::i18n::{t, tf, tn};
use crate::icons::{Glyph, Icon};
use crate::state::app;
use crate::ui::offline::{GoOnline, is_offline};
use crate::ui::*;

/// Why it asks once more after an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Again {
    /// It is about the same, but not about the same texts: something changed while it was being read.
    Changed,
    /// It is about something else.
    Another,
}

/// The same question, also with other numbers: only `which` says what a yes is for.
pub fn same(a: &SyncQuestion, b: &SyncQuestion) -> bool {
    use SyncQuestion::*;
    match (a, b) {
        (StartedAgain { which: a, .. }, StartedAgain { which: b, .. })
        | (ManyGone { which: a, .. }, ManyGone { which: b, .. }) => a == b,
        _ => a == b,
    }
}

/// `None`: it is the one that was just answered, and there is nothing new to say of it.
pub fn again(answered: &SyncQuestion, now: &SyncQuestion) -> Option<Again> {
    use SyncQuestion::*;
    if same(answered, now) {
        return None;
    }
    Some(match (answered, now) {
        (StartedAgain { .. }, StartedAgain { .. })
        | (NowPublic | NowOrganization, NowPublic | NowOrganization) => Again::Changed,
        (ManyGone { here: a, .. }, ManyGone { here: b, .. }) if a == b => Again::Changed,
        _ => Again::Another,
    })
}

/// How many texts of this computer go away if the person goes on.
pub fn leaves(question: &SyncQuestion) -> u32 {
    match question {
        SyncQuestion::StartedAgain { gone, .. } => *gone,
        SyncQuestion::ManyGone { items, here, .. } if !here => *items,
        _ => 0,
    }
}

/// The question, said.
#[derive(Clone, Debug, PartialEq)]
struct Said {
    title: String,
    /// What was found.
    text: String,
    /// What will happen, exactly, if the person goes on.
    then: Vec<String>,
    /// The button that goes on.
    go_on: String,
    /// It is lost for other people too.
    danger: bool,
}

/// `sends`: what this person writes reaches the others.
fn say(question: &SyncQuestion, name: &str, sends: bool) -> Said {
    let named = |key: &str| tf(key, &[("name", &name)]);
    let either =
        |if_sends: &'static str, if_reads: &'static str| t(if sends { if_sends } else { if_reads });
    match *question {
        SyncQuestion::NowPublic => Said {
            title: named("sharing.ask_public"),
            text: t("sharing.ask_public_text"),
            then: vec![either(
                "sharing.ask_public_then",
                "sharing.ask_public_then_reads",
            )],
            go_on: t("sharing.ask_public_do"),
            danger: false,
        },
        SyncQuestion::NowOrganization => Said {
            title: named("sharing.ask_org"),
            text: t("sharing.ask_org_text"),
            then: vec![either(
                "sharing.ask_org_then",
                "sharing.ask_public_then_reads",
            )],
            go_on: t("sharing.ask_org_do"),
            danger: false,
        },
        SyncQuestion::StartedAgain {
            gone: n,
            another_library,
            ..
        } => {
            let mut then = vec![t(if another_library {
                "sharing.ask_other_then"
            } else {
                "sharing.ask_again_then"
            })];
            then.push(match n {
                0 => t("sharing.ask_none_goes"),
                n if sends => tn("sharing.ask_go", n),
                n => tn("sharing.ask_go_reads", n),
            });
            // What was not sent yet goes there too: it matters when it is the library of somebody else.
            then.extend(sends.then(|| t("sharing.ask_again_sends")));
            Said {
                title: named(if another_library {
                    "sharing.ask_other"
                } else {
                    "sharing.ask_again"
                }),
                text: t(if another_library {
                    "sharing.ask_other_text"
                } else {
                    "sharing.ask_again_text"
                }),
                then,
                go_on: t(if another_library {
                    "sharing.ask_other_do"
                } else {
                    "sharing.ask_again_do"
                }),
                danger: false,
            }
        }
        SyncQuestion::ManyGone {
            items, of, here, ..
        } => Said {
            title: tf(
                if here {
                    "sharing.ask_missing"
                } else {
                    "sharing.ask_gone"
                },
                &[("n", &items), ("of", &of), ("name", &name)],
            ),
            text: t(if here {
                "sharing.ask_missing_text"
            } else {
                "sharing.ask_gone_text"
            }),
            then: if here {
                vec![t("sharing.ask_missing_then")]
            } else {
                let key = if sends {
                    "sharing.ask_go"
                } else {
                    "sharing.ask_go_reads"
                };
                vec![tn(key, items)]
            },
            go_on: t(if here {
                "sharing.ask_missing_do"
            } else {
                "sharing.ask_gone_do"
            }),
            danger: here,
        },
    }
}

/// What to ask whoever looks after the library, ready to be sent.
fn message(question: &SyncQuestion, name: &str, url: &str) -> String {
    tf(
        match question {
            SyncQuestion::NowPublic => "sharing.ask_message_public",
            SyncQuestion::NowOrganization => "sharing.ask_message_org",
            SyncQuestion::StartedAgain { .. } => "sharing.ask_message_again",
            SyncQuestion::ManyGone { .. } => "sharing.ask_message_gone",
        },
        &[("name", &name), ("url", &url)],
    )
}

#[component]
pub fn Question(
    here: Here,
    /// Of the library.
    name: String,
    question: SyncQuestion,
    /// It asked before, and this is not the same.
    again: Option<Again>,
    sheet: RwSignal<Option<Sheet>>,
    #[prop(into)] busy: Signal<bool>,
    #[prop(into)] on_later: Callback<()>,
    #[prop(into)] on_go: Callback<(SyncQuestion,)>,
) -> impl IntoView {
    let said = say(&question, &name, here.now(|l| l.can_edit));
    let accept = question.clone();
    view! {
        <section class="card question" aria-labelledby="library-question">
            <span class="question-icon">
                <Glyph icon=Icon::Decide />
            </span>
            <div class="question-body">
                {again
                    .map(|again| {
                        view! {
                            <p class="question-again">
                                {t(
                                    match again {
                                        Again::Changed => "sharing.ask_changed",
                                        Again::Another => "sharing.ask_one_more",
                                    },
                                )}
                            </p>
                        }
                    })}
                <h2 id="library-question" tabindex="-1">
                    {said.title}
                </h2>
                <p>{said.text}</p>
                <p>{t("sharing.ask_nothing_moved")}</p>
                <div class="question-then">
                    <strong>{t("sharing.ask_then")}</strong>
                    <ul class="points">
                        {said.then.into_iter().map(|line| view! { <li>{line}</li> }).collect_view()}
                    </ul>
                </div>
                <div class="question-actions">
                    <Button tone=Tone::Primary on_press=on_later>
                        {t("sharing.ask_later")}
                    </Button>
                    <Button
                        tone=if said.danger { Tone::Danger } else { Tone::Normal }
                        class="btn-long"
                        busy
                        disabled=move || is_offline()
                        on_press=move || on_go.run((accept.clone(),))
                    >
                        {said.go_on}
                    </Button>
                </div>
                {move || {
                    is_offline()
                        .then(|| {
                            view! {
                                <div class="question-offline">
                                    <span class="muted">{t("sharing.ask_offline")}</span>
                                    <GoOnline />
                                </div>
                            }
                        })
                }}
                <Others here question name sheet />
            </div>
        </section>
    }
}

/// What else can be done before answering.
#[component]
fn Others(
    here: Here,
    question: SyncQuestion,
    name: String,
    sheet: RwSignal<Option<Sheet>>,
) -> impl IntoView {
    let shared = here.now(|l| l.kind == LibraryKind::Shared);
    let (url, mine, at_github) = here.now(|l| {
        l.remote.as_ref().map_or_else(Default::default, |r| {
            (
                r.url.clone(),
                r.role == Some(Role::Admin),
                r.host == "github.com",
            )
        })
    });
    let ask = message(&question, &name, &url);
    let missing = matches!(question, SyncQuestion::ManyGone { here: true, .. });
    let opened = matches!(
        question,
        SyncQuestion::NowPublic | SyncQuestion::NowOrganization
    );
    view! {
        <ul class="question-others" aria-label=t("sharing.ask_others")>
            {missing
                .then(|| {
                    view! {
                        <Other text=t("sharing.ask_see_deleted_text") on_press=move || here.show_deleted()>
                            {t("sharing.ask_see_deleted")}
                        </Other>
                    }
                })}
            {(opened && mine && at_github)
                .then(|| {
                    let page = format!("{url}/settings");
                    view! {
                        <Other
                            text=t("sharing.ask_close_again_text")
                            on_press=move || app().ask_to_open(page.clone())
                        >
                            {t("sharing.ask_close_again")}
                        </Other>
                    }
                })}
            {(shared && !mine && !missing)
                .then(|| {
                    view! {
                        <Other
                            text=t("sharing.ask_owner_text")
                            on_press=move || {
                                app()
                                    .run_then(
                                        CopyText { text: ask.clone() },
                                        |()| app().toasts.done(t("sharing.message_copied")),
                                    )
                            }
                        >
                            {t("sharing.ask_owner")}
                        </Other>
                    }
                })}
            {shared
                .then(|| {
                    view! {
                        <Other text=t("sharing.ask_keep_text") on_press=move || sheet.set(Some(Sheet::Stop))>
                            {t("sharing.ask_keep")}
                        </Other>
                    }
                })}
        </ul>
    }
}

/// A way out that is not the one of the buttons, and what it does.
#[component]
pub fn Other(
    #[prop(into)] text: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(into)] on_press: Callback<()>,
    children: Children,
) -> impl IntoView {
    view! {
        <li>
            <button
                type="button"
                class="link-btn"
                disabled=move || disabled.get()
                on:click=move |_| on_press.run(())
            >
                {children()}
            </button>
            <span class="muted">{text}</span>
        </li>
    }
}

#[cfg(test)]
mod tests {
    use library_core::Lang;

    use super::*;
    use crate::i18n;

    fn all() -> Vec<SyncQuestion> {
        let mut all = vec![SyncQuestion::NowPublic, SyncQuestion::NowOrganization];
        for another_library in [false, true] {
            for gone in [0, 1, 7] {
                all.push(SyncQuestion::StartedAgain {
                    gone,
                    another_library,
                    which: "a".into(),
                });
            }
        }
        for here in [false, true] {
            all.push(SyncQuestion::ManyGone {
                items: 6,
                of: 10,
                here,
                which: "a".into(),
            });
        }
        all
    }

    #[test]
    fn a_question_says_which_one_it_is_and_what_goes_away() {
        for lang in Lang::ALL {
            i18n::use_lang(*lang);
            for question in all() {
                for sends in [false, true] {
                    let said = say(&question, "Ventas", sends);
                    let whole = format!("{said:?}");
                    assert!(said.title.contains("Ventas"), "{lang} {whole}");
                    assert!(!said.then.is_empty(), "{lang} {whole}");
                    let all = format!("{}{}{}", said.title, said.text, said.then.join(""));
                    assert!(!all.contains('{'), "{lang} {all}");
                    if leaves(&question) > 0 {
                        let n = leaves(&question).to_string();
                        assert!(said.then.join(" ").contains(&n), "{lang} {whole}");
                    }
                    // Only what other people lose is red.
                    let here = matches!(question, SyncQuestion::ManyGone { here: true, .. });
                    assert_eq!(said.danger, here);
                }
            }
        }
    }

    #[test]
    fn a_question_after_another_says_what_is_new() {
        let gone = |items, here, which: &str| SyncQuestion::ManyGone {
            items,
            of: 10,
            here,
            which: which.into(),
        };
        let started = |gone, which: &str| SyncQuestion::StartedAgain {
            gone,
            another_library: false,
            which: which.into(),
        };
        let first = gone(6, true, "a");
        // The numbers say nothing: six others can be missing now, or the same ones of a bigger library.
        assert_eq!(again(&first, &gone(6, true, "b")), Some(Again::Changed));
        assert_eq!(again(&first, &gone(7, true, "a")), None);
        assert_eq!(again(&first, &gone(6, false, "b")), Some(Again::Another));
        assert_eq!(again(&started(2, "a"), &started(3, "a")), None);
        assert_eq!(
            again(&started(2, "a"), &started(2, "b")),
            Some(Again::Changed)
        );
        let (public, organization) = (SyncQuestion::NowPublic, SyncQuestion::NowOrganization);
        assert_eq!(again(&public, &started(2, "a")), Some(Again::Another));
        assert_eq!(again(&organization, &public), Some(Again::Changed));
        assert_eq!(again(&public, &public), None);
        assert_eq!(leaves(&first), 0, "they are already missing here");
        assert_eq!(leaves(&gone(6, false, "a")), 6);
    }
}
