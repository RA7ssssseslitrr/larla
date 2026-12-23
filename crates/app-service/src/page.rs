//! What people see first of a shared library when they open its address in a browser: its page and its description.

use app_shared::*;
use library_core::Lang;
use library_core::manifest::Manifest;
use library_store::AboutSent;

use crate::Service;
use crate::state::Remote;

/// The name and the description were written by a person: in the page they are only text.
fn plain(text: &str) -> String {
    let mut all = String::new();
    for c in text.chars() {
        if "\\`*_{}[]<>()#+!|".contains(c) {
            all.push('\\');
        }
        all.push(if c.is_control() { ' ' } else { c });
    }
    all
}

/// The part of the page that follows what the library says of itself.
fn heading(name: &str, description: &str) -> String {
    let mut heading = format!("# {}\n\n", plain(name));
    if !description.trim().is_empty() {
        heading.push_str(&plain(description));
        heading.push_str("\n\n");
    }
    heading
}

fn how_to_open_it(lang: Lang) -> String {
    match lang {
        Lang::En => format!(
            "This is a library of prompts, skills and other things for using AI, made with [{APP_NAME}]({PROJECT_URL}). To have it on your computer, open the program, choose «Open with a link» and paste the address of this page."
        ),
        Lang::Es => format!(
            "Esto es una biblioteca de prompts, skills y otras cosas para usar la IA, hecha con [{APP_NAME}]({PROJECT_URL}). Para tenerla en tu ordenador, abre el programa, elige «Abrir con un enlace» y pega la dirección de esta página."
        ),
        Lang::PtBr => format!(
            "Esta é uma biblioteca de prompts, skills e outras coisas para usar IA, feita com [{APP_NAME}]({PROJECT_URL}). Para tê-la no seu computador, abra o programa, escolha «Abrir com um link» e cole o endereço desta página."
        ),
        Lang::Ja => format!(
            "これは [{APP_NAME}]({PROJECT_URL}) で作られた、AI を使うためのプロンプトやスキルなどのライブラリです。お使いのパソコンに入れるには、プログラムを開き、「リンクで開く」を選んで、このページのアドレスを貼り付けてください。"
        ),
    }
}

pub(crate) fn welcome(name: &str, description: &str, lang: Lang) -> String {
    heading(name, description) + &how_to_open_it(lang) + "\n"
}

/// The page with what the library says now, if it still begins as this program wrote it. The rest stays as it is: somebody
/// can have added something, and another version of the program can have written it with other words.
pub(crate) fn next_page(there: &str, before: &Manifest, now: &Manifest) -> Option<String> {
    let rest = there.strip_prefix(&heading(&before.name, &before.description))?;
    Some(heading(&now.name, &now.description) + rest)
}

impl Service {
    /// The name or the description of a library was just sent. If what people see there could not follow it, the person
    /// has to know: they may have taken something out of it.
    pub(crate) fn follow_the_page(&self, library: &str, remote: &Remote, sent: &AboutSent) {
        let (before, now) = (&sent.before, &sent.now);
        let tell = |what| {
            let values = vec![now.name.clone(), remote.url.clone()];
            self.notice_of(library, what, values);
        };
        let has_the_old = |page: &str| {
            let ours = heading(&now.name, &now.description);
            let rest = page.strip_prefix(&ours).unwrap_or(page);
            // A library can be called with a word of the explanation.
            if Lang::ALL.iter().any(|l| rest.trim() == how_to_open_it(*l)) {
                return false;
            }
            let has = |old: &str| rest.contains(old) || rest.contains(&plain(old));
            let is_old = |old: &str, new: &str| old != new && !old.is_empty() && has(old);
            is_old(&before.name, &now.name) || is_old(&before.description, &now.description)
        };
        if sent.page.as_deref().is_some_and(has_the_old) {
            tell(NoticeKind::PageNotChanged);
        }
        if before.description == now.description {
            return;
        }
        if let Some(repo) = remote.repo() {
            let done = self.github().and_then(|github| {
                let done = github.change_description(&repo, &before.description, &now.description);
                done.map_err(crate::error::forge)
            });
            if done.is_err() {
                tell(NoticeKind::DescriptionNotChanged);
            }
        }
    }
}
