//! An item: its text as a letter with gaps, what has to be known before using it and the big button that copies it.

mod about;
mod by_ai;
mod copy;
mod head;
mod in_ais;
mod review;

use app_shared::{GetItem, ItemDetail, ItemRef};
use leptos::prelude::*;
use library_core::{ItemKind, Lang, Permission};

use self::about::{About, Files};
use self::by_ai::ByAi;
use self::copy::{CopyBar, GapsBar};
use self::head::Head;
use self::in_ais::OlderInAis;
use self::review::NotReviewed;
use super::editor::half::HalfHere;
use super::item_sheets::ItemSheets;
use crate::dom;
use crate::i18n::t;
use crate::icons::Icon;
use crate::nav::ItemSheet;
use crate::parts::{
    AlwaysRead, GapsForm, Letter, PermissionList, Prose, SafetyFindings, SupportReader,
    UntrustedNotice, gaps_of,
};
use crate::state::{Load, app, ask};
use crate::ui::{Button, ErrorNotice, Skeleton, Tone};

/// To bring the item again after changing it from here, and where the keyboard goes then: the button that was pressed
/// may be gone.
#[derive(Clone, Copy)]
struct Again {
    turn: Trigger,
    focus: StoredValue<Option<&'static str>>,
}

impl Again {
    /// Say it before giving the order: the program can tell of the change before answering.
    fn will_change(self, yes: bool) {
        self.will_focus(yes.then_some(".detail-head h1"));
    }

    fn will_focus(self, on: Option<&'static str>) {
        let _ = self.focus.try_update_value(|now| *now = on);
    }

    fn drawn(self) {
        if let Some(on) = self.focus.try_update_value(Option::take).flatten() {
            dom::next_frame(move || {
                if let Some(root) = dom::root() {
                    by_ai::focus_or_title(&root, on);
                }
            });
        }
    }
}

#[component]
pub fn ItemView(
    #[prop(into)] item: Signal<Option<ItemRef>>,
    #[prop(into)] sheet: Signal<Option<ItemSheet>>,
) -> impl IntoView {
    let app = app();
    // The language to read it in: the one of the list until another is chosen for this item.
    let chosen = RwSignal::new(None::<(ItemRef, Lang)>);
    let order = Memo::new(move |_| {
        let item = item.get()?;
        let lang = chosen
            .get()
            .filter(|(of, _)| *of == item)
            .map_or_else(|| app.lang(), |(_, lang)| lang);
        Some((item, lang))
    });
    let again = Again {
        turn: Trigger::new(),
        focus: StoredValue::new(None),
    };
    let detail = ask(move || {
        app.follow_content();
        again.turn.track();
        order.get().map(|(item, lang)| GetItem {
            item,
            lang: Some(lang),
        })
    });
    // The star and the times it was used change without drawing the text again: whoever is writing in it stays there.
    let favorite = Memo::new(move |_| detail.with(|d| d.ready().is_some_and(|d| d.card.favorite)));
    let shown = Memo::new_with_compare(
        move |_| detail.get(),
        |before, now| !same_letter(before, now),
    );
    // What the person has in front, to notice that others changed it.
    let in_front = StoredValue::new(None::<ItemDetail>);
    move || match shown.get() {
        Load::Waiting => view! { <div class="detail"><Skeleton rows=6 /></div> }.into_any(),
        Load::Failed(error) => view! {
            <div class="detail">
                <CloseItem />
                <ErrorNotice error />
            </div>
        }
        .into_any(),
        Load::Ready(detail) => {
            let read_in = move |lang: Lang| {
                if let Some(item) = item.get_untracked() {
                    chosen.set(Some((item, lang)));
                }
            };
            let before = in_front.try_update_value(|now| now.replace(detail.clone()));
            let changed = before
                .flatten()
                .is_some_and(|before| is_another_text(&before, &detail));
            if changed && sheet.get_untracked() == Some(ItemSheet::Install) {
                read_it_again();
            }
            again.drawn();
            view! { <Opened detail favorite sheet again on_lang=read_in /> }.into_any()
        }
    }
}

/// The same item in the same language, with other words.
fn is_another_text(before: &ItemDetail, now: &ItemDetail) -> bool {
    (&before.card.item, before.card.lang) == (&now.card.item, now.card.lang)
        && before.fingerprint != now.fingerprint
}

/// Nobody has read what the sheet would install now: it goes away, and the text is what is left.
fn read_it_again() {
    dom::next_frame(|| {
        app().nav.sheet(None);
        app().toasts.info(t("item.by_ai_changed"));
        by_ai::show();
    });
}

/// Nothing has changed but what copying it changes.
fn same_letter(before: Option<&Load<ItemDetail>>, now: Option<&Load<ItemDetail>>) -> bool {
    let (Some(Load::Ready(before)), Some(Load::Ready(now))) = (before, now) else {
        return before == now;
    };
    let still = |detail: &ItemDetail| {
        let mut detail = detail.clone();
        detail.card.favorite = false;
        detail.card.used = 0;
        detail.blanks.iter_mut().for_each(|blank| blank.last = None);
        detail
    };
    still(before) == still(now)
}

/// Back to the list, when both do not fit side by side.
#[component]
fn CloseItem() -> impl IntoView {
    view! {
        <span class="close-item">
            <Button tone=Tone::Quiet icon=Icon::Back on_press=|| app().nav.close_item()>
                {t("item.back_to_list")}
            </Button>
        </span>
    }
}

#[component]
fn Opened(
    detail: ItemDetail,
    favorite: Memo<bool>,
    #[prop(into)] sheet: Signal<Option<ItemSheet>>,
    again: Again,
    #[prop(into)] on_lang: Callback<(Lang,)>,
) -> impl IntoView {
    let app = app();
    // The support file that is being read.
    let reading = RwSignal::new(None::<String>);
    let read = move |file: String| reading.set(Some(file));
    let lang = detail.card.lang;
    // From a sheet that needs that the person looks at the text first, in the language that they chose there.
    let look = move |to: Lang| {
        if to == lang {
            by_ai::show();
        } else {
            again.will_focus(Some(by_ai::PLACE));
            on_lang.run((to,));
        }
    };
    let gaps = gaps_of(&detail.card.item, &detail.blanks);
    let card = &detail.card;
    let kind = card.item.path.kind;
    let id = card.item.library.clone();
    let library = Memo::new(move |_| app.library(&id));
    let has_gaps = !gaps.is_empty();
    let trusted = Memo::new(move |_| library.with(|l| l.as_ref().is_some_and(|l| l.trusted)));
    // Anybody can write in their own text that a person reviewed it.
    let said = detail.reviewed;
    let reviewed = Signal::derive(move || said && trusted.get());
    let about = detail.clone();
    let help = (!detail.help_html.trim().is_empty()).then(|| detail.help_html.clone());

    view! {
        <article class="detail">
            <div class="detail-scroll">
                <div class="detail-column">
                    <CloseItem />
                    <Head detail=detail.clone() favorite on_lang />
                    <HalfHere detail=detail.clone() />
                    <OlderInAis item=detail.card.item.clone() lang=card.lang sheet />
                    {detail.written_by_ai.then(|| view! { <ByAi detail=detail.clone() again /> })}
                    {move || library.get().map(|library| view! { <UntrustedNotice library /> })}
                    <SafetyFindings findings=detail.checks.safety.clone() on_read=read />
                    <NotReviewed detail=detail.clone() reviewed />
                    <div class="reading">
                        <div class="reading-main">
                            {has_gaps
                                .then(|| view! { <GapsBar gaps=gaps.clone() /> })}
                            {
                                let gaps = gaps.clone();
                                move || {
                                    (has_gaps && app.blanks_in_form.get()).then(|| view! { <GapsForm gaps=gaps.clone() /> })
                                }
                            }
                            <section class="letter" aria-label=t(text_name(kind))>
                                <Letter html=detail.text_html.clone() gaps=gaps.clone() lang=card.lang />
                            </section>
                            {help
                                .map(|html| {
                                    view! {
                                        <section class="help">
                                            <Prose html lang=card.lang />
                                        </section>
                                    }
                                })}
                        </div>
                        <aside class="reading-side">
                            {kind
                                .declares_permissions()
                                .then(|| {
                                    let permissions: Option<Vec<Permission>> = detail.meta.permissions.clone();
                                    view! { <PermissionList permissions /> }
                                })}
                            {detail
                                .for_ais
                                .clone()
                                .map(|for_ais| view! { <AlwaysRead for_ais lang=card.lang /> })}
                            <Files detail=detail.clone() on_read=read />
                            {move || view! { <About detail=about.clone() trusted=trusted.get() /> }}
                        </aside>
                    </div>
                </div>
            </div>
            <CopyBar detail=detail.clone() gaps />
        </article>
        <SupportReader item=detail.card.item.clone() reading />
        <ItemSheets sheet detail on_look=look />
    }
}

/// What the main text of each kind is called.
fn text_name(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Prompt => "item.text_prompt",
        ItemKind::Skill | ItemKind::Agent => "item.text_instructions",
        ItemKind::Process => "item.text_steps",
        ItemKind::Guide | ItemKind::Plugin | ItemKind::Flow => "item.text_guide",
    }
}
