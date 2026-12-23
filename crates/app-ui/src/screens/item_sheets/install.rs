//! Put a skill or an agent in an AI program of this computer. The AI will do what it says, so what it can do and what
//! the checks found go before the button.

mod done;
mod form;
mod programs;

use app_shared::{AiTool, InstalledItem, ItemDetail, ListAiTools, ListInstalled};
use leptos::prelude::*;
use library_core::{ItemKind, Lang};

use self::done::Done;
use self::form::Form;
use crate::dom;
use crate::i18n::{self, t, tf};
use crate::nav::{ItemSheet, Route};
use crate::screens::ai_programs::words;
use crate::state::{Load, app, ask};
use crate::ui::{
    Button, Dialog, DialogActions, DialogBody, ErrorNotice, Go, Notice, Place, Skeleton, Tone,
    few_lines,
};

#[component]
pub fn Install(
    detail: ItemDetail,
    /// Closes the sheet and takes the person to what they have to look at.
    on_look: Callback<(Lang,)>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let kind = detail.card.item.path.kind;
    let title = detail.card.title.clone();
    let lang = detail.card.lang;
    let tools = ask(|| Some(ListAiTools {}));
    let installed = ask(|| Some(ListInstalled {}));
    let done = RwSignal::new(None::<(InstalledItem, bool)>);
    let detail = StoredValue::new(detail);
    // The list of programs does not change while the sheet is open, but drawing it twice would lose what was chosen.
    let state = Memo::new(move |_| match (tools.get(), installed.get()) {
        (Load::Ready(tools), Load::Ready(installed)) => Load::Ready((tools, installed)),
        (Load::Failed(error), _) | (_, Load::Failed(error)) => Load::Failed(error),
        _ => Load::Waiting,
    });
    view! {
        <Dialog title=t("item.install") place=Place::Side on_close>
            {move || {
                let title = title.clone();
                let about = move || view! { <p class="muted" lang=lang.as_str() use:few_lines>{title}</p> };
                if !matches!(kind, ItemKind::Skill | ItemKind::Agent) {
                    return view! { <NotForThis /> }.into_any();
                }
                if let Some((item, new)) = done.get() {
                    let tools = tools.with_untracked(|t| t.ready().cloned().unwrap_or_default());
                    return view! { <Done item new tools done on_close /> }.into_any();
                }
                match state.get() {
                    Load::Waiting => view! { <DialogBody>{about()} <Skeleton /></DialogBody> }.into_any(),
                    Load::Failed(error) => {
                        view! { <DialogBody>{about()} <ErrorNotice error /></DialogBody> }.into_any()
                    }
                    Load::Ready((tools, installed)) => {
                        let detail = detail.get_value();
                        if tools.iter().any(|t| t.found && words::folder_of(t, kind).is_some()) {
                            view! { <Form detail tools installed done on_look on_close /> }.into_any()
                        } else {
                            view! { <NoProgram kind tools /> }.into_any()
                        }
                    }
                }
            }}
        </Dialog>
    }
}

/// Prompts, processes and guides: nothing in the program leads here, but an address can.
#[component]
fn NotForThis() -> impl IntoView {
    view! {
        <DialogBody>
            <p>{t("ai.install_not_for_this")}</p>
            <Go to=Route::AiPrograms class="link-btn">
                {t("ai.see_programs")}
            </Go>
        </DialogBody>
    }
}

#[component]
fn NoProgram(kind: ItemKind, tools: Vec<AiTool>) -> impl IntoView {
    let names: Vec<_> = tools
        .into_iter()
        .filter(|t| words::folder_of(t, kind).is_some())
        .map(|t| t.name)
        .collect();
    view! {
        <DialogBody>
            <Notice title=t("ai.install_no_program")>
                <p>{tf("ai.install_no_program_text", &[("names", &i18n::list(&names))])}</p>
            </Notice>
        </DialogBody>
        <DialogActions>
            <Button tone=Tone::Primary on_press=|| app().nav.sheet(Some(ItemSheet::Export))>
                {t("item.export")}
            </Button>
        </DialogActions>
    }
}

fn in_sheet(run: impl FnOnce(&web_sys::HtmlElement) + 'static) {
    dom::next_frame(move || {
        if let Some(root) = dom::root()
            && let Some(sheet) = dom::all(&root, "dialog[open]").last()
        {
            run(sheet);
        }
    });
}

/// The sheet opens before it knows what to show, and changes with what is done: the keyboard goes to what matters now.
fn focus(selector: &'static str) {
    in_sheet(move |sheet| {
        dom::focus_first(sheet, selector);
    });
}

fn bring_into_view(selector: &'static str) {
    in_sheet(move |sheet| {
        if let Some(found) = dom::all(sheet, selector).first() {
            dom::scroll_to_see(found);
        }
    });
}

const MAIN_BUTTON: &str = ".dialog-actions .btn-primary";
