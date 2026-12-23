//! What is looked at before a library leaves: the texts of an AI that nobody has read, which stop it, and what is only
//! said.

use library_core::Meta;
use library_core::checks::{Finding, Severity};

use super::*;

/// The program brings 200 at a time. With `ai-turns` they come in turns that somebody can read.
const AT_ONCE: usize = 200;
const TURN: usize = 25;

const TASKS: [&str; 4] = ["Escribir", "Revisar", "Resumir", "Traducir"];
const THINGS: [&str; 10] = [
    "un correo a un proveedor",
    "la carta del menú",
    "una oferta de trabajo",
    "el pedido de la semana",
    "una reseña",
    "un aviso para los clientes",
    "la ficha de un producto",
    "el cartel del escaparate",
    "las preguntas más frecuentes",
    "la lista de alérgenos",
];

fn found(stored: &Stored, text: &ItemText, code: &str, values: Vec<String>) -> Blocked {
    Blocked {
        item: Some(stored.item.clone()),
        title: text.meta.title.clone(),
        finding: Finding {
            code: code.into(),
            severity: Severity::Info,
            field: None,
            excerpt: None,
            values,
            blocks_sharing: false,
            more: 0,
        },
        allow_id: String::new(),
    }
}

/// Of this exact text.
fn allow_id(text: &ItemText) -> String {
    let whole = fingerprint::of(text);
    let start = whole.len().saturating_sub(16);
    whole.get(start..).unwrap_or_default().to_owned()
}

/// The text of now, as the only thing that an AI wrote in it.
fn of_an_ai(text: &ItemText) -> Version {
    Version {
        info: VersionInfo {
            number: 1,
            id: format!("ai-{}", text.lang),
            at: now() - 1_800,
            author: "Claude".into(),
            fingerprint: fingerprint::of(text),
            reason: "ai".into(),
        },
        lang: text.lang,
        text: text.clone(),
    }
}

impl Demo {
    /// An AI wrote the texts of the first `count` items.
    pub(super) fn write_as_an_ai(&self, library: &str, count: usize) {
        let mut items = self.items.borrow_mut();
        let of_it = items.iter_mut().filter(|s| s.item.library == library);
        for stored in of_it.take(count) {
            stored.versions = stored.texts.values().map(of_an_ai).collect();
        }
    }

    /// Forty short texts, all of an AI.
    pub(super) fn write_many(&self, library: &str) {
        let texts = THINGS.iter().flat_map(|thing| {
            TASKS.map(|task| {
                let mut meta = Meta::new(ItemKind::Prompt, format!("{task} {thing}"));
                meta.description = format!("Para {} {thing} sin empezar de cero.", task.to_lowercase());
                ItemText {
                    lang: Lang::Es,
                    meta,
                    body: format!(
                        "Ayúdame a {} {thing} de {{{{nombre_del_negocio}}}}.\n\n1. Pregúntame lo que \
                         falte.\n2. Propón un texto corto y claro.\n3. No inventes ningún dato.",
                        task.to_lowercase()
                    ),
                }
            })
        });
        let new = texts.enumerate().map(|(n, text)| Stored {
            item: in_out::in_library(library, ItemKind::Prompt, &format!("de-una-ia-{}", n + 1)),
            versions: vec![of_an_ai(&text)],
            texts: BTreeMap::from([(text.lang, text)]),
            favorite: false,
            used: 0,
            updated: now() - 1_800,
            last: HashMap::new(),
            looked: vec![],
        });
        self.items.borrow_mut().extend(new);
    }

    /// Looking can give another name to a skill, or to a text whose title changed: the old one is good for nothing. With
    /// `renames`, the last text has a new one each time. With `keys-late`, somebody writes a key after the first look.
    pub fn before_checking(&self, library: &str) {
        if library != "recetas" {
            return;
        }
        let turn = self.sharing.checks.get() + 1;
        self.sharing.checks.set(turn);
        if turn == 2 && word("libraries", "keys-late") {
            self.put_key(library, "respuesta-a-un-cliente");
        }
        if !word("libraries", "renames") {
            return;
        }
        let mut items = self.items.borrow_mut();
        let last = items.iter_mut().rfind(|s| s.item.library == library);
        if let Some(stored) = last {
            stored.item.path.slug = format!("nombre-nuevo-{turn}");
        }
    }

    pub(super) fn let_through(&self, library: &str, allow: Vec<String>) {
        let mut all = self.sharing.allowed.borrow_mut();
        all.entry(library.to_owned()).or_default().extend(allow);
    }

    /// Texts that an AI wrote and nobody has read.
    pub fn unread(&self, library: &str) -> Vec<Blocked> {
        let allowed = self.sharing.allowed.borrow();
        let is_allowed = |id: &String| allowed.get(library).is_some_and(|all| all.contains(id));
        let items = self.items.borrow();
        let at_once = if word("libraries", "ai-turns") {
            TURN
        } else {
            AT_ONCE
        };
        items
            .iter()
            .filter(|s| s.item.library == library)
            .flat_map(|stored| {
                stored.texts.values().filter_map(move |text| {
                    let of_it = stored.versions.iter().filter(|v| v.lang == text.lang);
                    let unread = texts::is_from_ai(of_it.map(|v| &v.info))
                        && !stored.looked.contains(&fingerprint::of(text));
                    unread.then(|| Blocked {
                        allow_id: allow_id(text),
                        ..found(stored, text, "written_by_ai", vec![text.lang.to_string()])
                    })
                })
            })
            .filter(|one| !is_allowed(&one.allow_id))
            .take(at_once)
            .collect()
    }

    /// Two texts that say where they come from: one will not say it, and the other names something that is gone.
    pub fn origins(&self, library: &str) -> Vec<Blocked> {
        if !word("libraries", "origins") {
            return vec![];
        }
        let items = self.items.borrow();
        let of_it = items.iter().filter(|s| s.item.library == library);
        of_it
            .zip([
                ("credit_taken_out", "Correo a un proveedor", "Marcos Gil"),
                ("original_missing", "Plantilla de ofertas", "Lucía Vega"),
            ])
            .filter_map(|(stored, (code, title, author))| {
                let values = vec![title.into(), author.into()];
                Some(found(stored, stored.texts.values().next()?, code, values))
            })
            .collect()
    }
}
