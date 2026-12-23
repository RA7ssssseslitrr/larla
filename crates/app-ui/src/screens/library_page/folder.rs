//! The files of the folder of a library that the program cannot use: somebody put them there with another program, or they
//! were damaged.

use app_shared::{LibraryProblems, ShowInFolder};
use leptos::prelude::*;

use super::Here;
use super::state::{Reason, left};
use crate::i18n::{t, tn};
use crate::parts::Fold;
use crate::state::{Load, app, ask};
use crate::ui::{Button, Group};

/// Folded, and only when there are some: the rest of the library is fine.
#[component]
pub fn Problems(here: Here) -> impl IntoView {
    let found = ask(move || {
        app().follow_content();
        Some(LibraryProblems { library: here.id() })
    });
    move || {
        let Load::Ready(files) = found.get() else {
            return None;
        };
        let left = left(files);
        let show = move || {
            app().run(ShowInFolder {
                library: here.id(),
                item: None,
            })
        };
        (left.total > 0).then(|| {
            view! {
                <Group>
                    <div class="row">
                        <Fold title=tn("sharing.problems", left.total)>
                            <p class="muted">{t("sharing.problems_text")}</p>
                            {left
                                .reasons
                                .into_iter()
                                .map(|(reason, paths)| view! { <Reason reason paths /> })
                                .collect_view()}
                            {(left.more > 0)
                                .then(|| view! { <p class="muted">{tn("sharing.ignored_more", left.more)}</p> })}
                            <Button on_press=show>{t("sharing.folder_show")}</Button>
                        </Fold>
                    </div>
                </Group>
            }
        })
    }
}
