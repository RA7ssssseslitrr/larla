use app_shared::ForAis;
use leptos::prelude::*;
use library_core::Lang;

use crate::i18n::t;
use crate::ui::Group;

/// What an AI has in every conversation once a skill or an agent is installed, whether it is used or not. It is shown
/// exactly as the AI will read it, because an order can hide there as well as in the text.
#[component]
pub fn AlwaysRead(for_ais: ForAis, lang: Lang) -> impl IntoView {
    let lang = lang.as_str();
    view! {
        <Group title=t("item.for_ais_title") note=t("item.for_ais_note")>
            <div class="always-read">
                <p lang=lang>{for_ais.description}</p>
                {for_ais
                    .compatibility
                    .map(|needs| {
                        view! {
                            <h3>{t("item.compatibility")}</h3>
                            <p lang=lang>{needs}</p>
                        }
                    })}
            </div>
        </Group>
    }
}
