//! Reading, inside the window of sharing, one of the texts that an AI wrote: all of it, with what goes with it, and then
//! saying that it is fine.

use app_shared::*;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::super::super::libraries::problem::Problem;
use super::look::{Look, next_unread};
use super::{Step, Work};
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::icons::Icon;
use crate::nav::Route;
use crate::parts::{PermissionList, SafetyFindings, SupportFiles, SupportReader};
use crate::screens::proposals::Reading;
use crate::state::{Load, ask};
use crate::transport::call;
use crate::ui::*;

#[component]
pub fn Read(work: Work, id: String) -> impl IntoView {
    let all = StoredValue::new(untrack(|| work.unread()));
    let Some(at) = all.with_value(|all| all.iter().position(|text| text.id == id)) else {
        return view! { <Look work /> }.into_any();
    };
    let (text, count) = all.with_value(|all| (all[at].clone(), all.len()));
    let turn = RwSignal::new(0u32);
    let item = StoredValue::new(text.item.clone());
    let lang = text.lang;
    let detail = ask(move || {
        turn.track();
        Some(GetItem {
            item: item.get_value(),
            lang,
        })
    });
    let changed = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<ApiError>);
    let file = RwSignal::new(None::<String>);

    let next = move || {
        let found = all.with_value(|all| {
            untrack(|| next_unread(all, Some(at), |id| work.is_decided(id)))
                .map(|n| all[n].id.clone())
        });
        work.step.set(found.map_or(Step::Look, Step::Read));
    };
    let is_last = all
        .with_value(|all| untrack(|| next_unread(all, Some(at), |id| work.is_decided(id))))
        .is_none();
    let fine = move || {
        let seen = detail.with_untracked(|d| d.ready().map(|d| d.fingerprint.clone()));
        let (Some(fingerprint), false) = (seen, busy.get_untracked()) else {
            return;
        };
        busy.set(true);
        error.set(None);
        let id = id.clone();
        spawn_local(async move {
            let answer = call(LooksGood {
                item: item.get_value(),
                fingerprint,
            })
            .await;
            if busy.try_set(false).is_some() {
                return;
            }
            match answer {
                Ok(_) => {
                    work.read.update(|all| all.push(id));
                    next();
                }
                // It was not lost: here is the text of now, still without a yes.
                Err(e) if e.code == ErrorCode::ChangedMeanwhile => {
                    changed.set(true);
                    turn.update(|n| *n += 1);
                    to_start();
                }
                // It has another name, or it is not here any more.
                Err(e) if e.code == ErrorCode::NotFound => work.check_again(),
                Err(e) => error.set(Some(e)),
            }
        });
    };
    let about = lang.filter(|_| text.one_of_several).map(i18n::lang_name);
    view! {
        <DialogBody>
            <div class="look-head" tabindex="-1">
                {(count > 1)
                    .then(|| {
                        view! { <p class="muted">{tf("sharing.ai_place", &[("n", &(at + 1)), ("of", &count)])}</p> }
                    })}
                <h3 lang=lang.map(|l| l.as_str())>{text.title}</h3>
                {about.map(|lang| view! { <p class="muted">{lang}</p> })}
            </div>
            {move || {
                changed
                    .get()
                    .then(|| view! { <Notice mood=Mood::Warn urgent=true title=t("item.by_ai_changed")>{None::<String>}</Notice> })
            }}
            {move || match detail.get() {
                Load::Waiting => view! { <Skeleton /> }.into_any(),
                Load::Failed(error) => view! { <Problem error retry=move || work.check_again() /> }.into_any(),
                Load::Ready(detail) => view! { <Whole detail file /> }.into_any(),
            }}
            <p class="ai-look-change">
                <Go to=Route::item(text.item) class="text-link">
                    {t("sharing.ai_change")}
                </Go>
                <span class="muted">{t("sharing.ai_change_text")}</span>
            </p>
            {move || error.get().map(|error| view! { <Problem error /> })}
        </DialogBody>
        <DialogActions>
            <Button class="btn-start" on_press=move || work.to_list(at)>
                {t("sharing.ai_back")}
            </Button>
            {(!is_last)
                .then(|| {
                    view! {
                        <Button tone=Tone::Quiet on_press=next>
                            {t("sharing.ai_later")}
                        </Button>
                    }
                })}
            <Button
                tone=Tone::Primary
                icon=Icon::Check
                busy
                disabled=move || detail.with(|d| d.ready().is_none())
                on_press=fine
            >
                {t("proposals.unread_fine")}
            </Button>
        </DialogActions>
        <SupportReader item=item.get_value() reading=file />
    }
        .into_any()
}

/// What changed is read from its beginning.
fn to_start() {
    dom::next_frame(|| {
        if let Some(root) = dom::root() {
            dom::focus_first(&root, "dialog[open] .look-head");
        }
    });
}

/// All that would leave with it, and not only its text.
#[component]
fn Whole(detail: ItemDetail, file: RwSignal<Option<String>>) -> impl IntoView {
    let ItemDetail {
        card,
        meta,
        body,
        checks,
        files,
        ..
    } = detail;
    let asks = card.item.path.kind.declares_permissions()
        || meta.permissions.as_ref().is_some_and(|p| !p.is_empty());
    let permissions = meta.permissions.clone();
    let draft = ItemDraft {
        lang: card.lang,
        meta,
        body,
    };
    let read = Callback::new(move |(name,): (String,)| file.set(Some(name)));
    let found = checks.safety.clone();
    view! {
        <SafetyFindings findings=checks.safety on_read=read />
        <Reading draft titled=false />
        {(!files.is_empty())
            .then(|| {
                view! {
                    <Group title=t("item.files")>
                        <SupportFiles files findings=found on_read=read />
                    </Group>
                }
            })}
        {asks.then(|| view! { <PermissionList permissions /> })}
    }
}
