//! What the demo begins with, which depends on the parameters of the address.

use super::*;

impl Demo {
    pub fn new() -> Demo {
        let empty = page_parameter("start").as_deref() == Some("empty");
        let mut settings = serde_json::to_value(Settings {
            onboarded: !empty,
            language: Some(Lang::Es),
            ..Settings::default()
        })
        .unwrap_or_default();
        if let Some(over) = page_parameter("settings").and_then(|s| serde_json::from_str(&s).ok()) {
            merge(&mut settings, over);
        }

        let mut libraries = vec![
            library(
                "personal",
                "My library",
                "",
                LibraryKind::Personal,
                "#2a5fc4",
            ),
            library(
                "community",
                "Community",
                "Prompts, skills, agents and guides for everybody.",
                LibraryKind::Community,
                "#2f6f5e",
            ),
        ];
        let mut items: Vec<Stored> = Vec::new();
        if !empty {
            let mut team = library(
                "team",
                "Ventas · Panadería Sol",
                "Lo que usamos a diario en ventas.",
                LibraryKind::Shared,
                "#b5486b",
            );
            team.sync = SyncState::Pending { changes: 2 };
            team.remote = Some(RemoteInfo {
                url: "https://github.com/panaderia-sol/ventas".into(),
                host: "github.com".into(),
                owner: "panaderia-sol".into(),
                repo: "ventas".into(),
                visibility: Some(Visibility::Private),
                role: Some(Role::Admin),
                whole_organization: false,
            });
            libraries.push(team);
        }
        if community_online() {
            open_community(&mut libraries, empty);
        }
        let twin = sharing::has_a_twin();
        if twin {
            libraries.push(sharing::twin());
        }
        let own = if empty { &[] } else { OWN };
        let twin = if twin { TWIN } else { &[] };
        for sample in COMMUNITY.iter().chain(own).chain(twin) {
            let Some((item, text)) = read(sample) else {
                crate::dom::log_error(&format!("the demo cannot read {}", sample.path));
                continue;
            };
            let updated = now() - sample.days * DAY - 4_000;
            let lang = text.lang;
            let version = |number: u32, at: i64, reason: &str, text: ItemText| Version {
                info: VersionInfo {
                    number,
                    id: format!("v{number}-{lang}"),
                    at,
                    author: text
                        .meta
                        .author
                        .clone()
                        .unwrap_or_else(|| "Ana Ruiz".into()),
                    fingerprint: fingerprint::of(&text),
                    reason: reason.into(),
                },
                lang,
                text,
            };
            let mut before = text.clone();
            before.body = before
                .body
                .lines()
                .filter(|l| !l.starts_with("3."))
                .collect::<Vec<_>>()
                .join("\n");
            let versions = match item.path.slug.as_str() {
                "respuesta-a-un-cliente" => long_history(&text, updated),
                // Nobody has changed it since it was written.
                "preparar-una-reunion" => vec![version(1, updated, "created", text.clone())],
                _ => vec![
                    version(1, updated - 9 * DAY, "created", before),
                    version(2, updated, "edited", text.clone()),
                ],
            };
            match items.iter_mut().find(|s| s.item == item) {
                Some(stored) => {
                    stored.texts.insert(lang, text);
                    stored.versions.extend(versions);
                }
                None => items.push(Stored {
                    item,
                    texts: BTreeMap::from([(lang, text)]),
                    favorite: sample.favorite && !empty,
                    used: if empty { 0 } else { sample.used },
                    updated,
                    last: HashMap::new(),
                    versions,
                    looked: vec![],
                }),
            }
        }
        // What a person reviewed is what it says now.
        for stored in &mut items {
            let texts: Vec<ItemText> = stored.texts.values().cloned().collect();
            for text in stored.texts.values_mut().filter(|t| t.meta.reviewed) {
                text.meta.reviewed_hash = Some(checks::review_hash(
                    &texts,
                    &texts::read_files(&stored.item),
                ));
            }
        }
        if community_online() && !empty {
            items.extend(to_propose(&items));
        }
        if texts::by_ai() {
            add_from_an_ai(&mut items);
        }
        if let Some((item, texts)) = texts::from_a_stranger() {
            items.push(Stored {
                item,
                versions: vec![],
                texts: texts.into_iter().map(|t| (t.lang, t)).collect(),
                favorite: false,
                used: 0,
                updated: now() - 86_400,
                last: HashMap::new(),
                looked: vec![],
            });
        }
        // The program remembers it by the name of the blank, whatever the text.
        for stored in &mut items {
            if ["personal", "twin"].contains(&stored.item.library.as_str()) {
                stored
                    .last
                    .insert("nombre_del_negocio".into(), "Panadería Sol".into());
            }
        }

        let community = |kind, slug: &str| ItemRef {
            library: "community".into(),
            path: ItemPath {
                kind,
                slug: slug.into(),
            },
        };
        let settings: Settings = serde_json::from_value(settings).unwrap_or_default();
        let text_of = |item: ItemRef| {
            let stored = items.iter().find(|s| s.item == item)?;
            pick(stored, Some(Lang::Es)).cloned().map(as_draft)
        };
        let weekly = text_of(ItemRef {
            library: "team".into(),
            ..community(ItemKind::Prompt, "resumen-semanal")
        });
        let minutes = text_of(community(ItemKind::Prompt, "acta-reunion"));
        let demo = Demo {
            picture: Cell::new(settings.look.background.kind == BackgroundKind::Picture),
            settings: RefCell::new(settings),
            libraries: RefCell::new(libraries),
            items: RefCell::new(items),
            deleted: RefCell::default(),
            collections: RefCell::new(if empty { vec![] } else { in_out::collections() }),
            account: RefCell::new(sharing::first_account().filter(|_| !empty)),
            tools: RefCell::new(in_out::tools()),
            installed: RefCell::new(if empty { vec![] } else { in_out::installed() }),
            sharing: sharing::Sharing::default(),
            import: RefCell::default(),
            together: Together::new(weekly, minutes),
            events: events::Events::new(),
            touched: Cell::new(false),
            polls: Cell::new(0),
            next: Cell::new(1),
        };
        demo.prepare_sharing();
        demo
    }
}

pub fn library(
    id: &str,
    name: &str,
    description: &str,
    kind: LibraryKind,
    color: &str,
) -> LibraryInfo {
    LibraryInfo {
        id: id.into(),
        name: name.into(),
        description: description.into(),
        kind,
        color: color.into(),
        items: 0,
        can_edit: kind != LibraryKind::Community,
        remote: None,
        sync: SyncState::LocalOnly,
        trusted: kind != LibraryKind::Shared,
        unsent: 0,
        shut: false,
        apart: 0,
    }
}

pub fn read(sample: &Sample) -> Option<(ItemRef, ItemText)> {
    let mut parts = sample.path.split('/');
    let kind = ItemKind::from_folder(parts.next()?)?;
    let mut name = parts
        .next()?
        .strip_suffix(".md")
        .or(sample.path.split('/').nth(1))?
        .to_owned();
    let mut lang = None;
    if kind == ItemKind::Skill {
        lang = parts
            .next()?
            .strip_prefix("SKILL.")?
            .strip_suffix(".md")
            .and_then(|l| l.parse().ok());
    } else if let Some((slug, code)) = name.clone().rsplit_once('.') {
        lang = code.parse().ok();
        name = slug.to_owned();
    }
    let item = ItemRef {
        library: sample.library.into(),
        path: ItemPath { kind, slug: name },
    };
    Some((item, file::read(sample.text, lang).ok()?))
}

/// Puts `over` on top of `base`, field by field.
fn merge(base: &mut Value, over: Value) {
    match (base, over) {
        (Value::Object(base), Value::Object(over)) => {
            for (key, value) in over {
                merge(base.entry(key).or_insert(Value::Null), value);
            }
        }
        (base, over) => *base = over,
    }
}

/// The life of an item: written here, changed by an AI, by another program and by somebody else, and gone back to.
fn long_history(now: &ItemText, updated: i64) -> Vec<Version> {
    let with = |title: &str, change: &dyn Fn(&str) -> String| {
        let mut text = now.clone();
        text.meta.title = title.into();
        text.body = change(&text.body);
        text
    };
    let title = now.meta.title.as_str();
    let first = with("Contestar a una queja", &|body| {
        body.replace(
            "2. Proponga **{{solución}}** y diga cuándo estará.",
            "2. Pida perdón una vez.",
        )
        .replace("\n3. Termine con una frase cercana, sin exagerar.", "")
        .replace("Como mucho 120 palabras. ", "")
    });
    let longer = with(title, &|body| {
        body.replace("Como mucho 120 palabras.", "Como mucho 300 palabras.")
    });
    let short = with(title, &|body| {
        body.replace("Como mucho 120 palabras.", "Como mucho 80 palabras.")
    });
    let story = [
        // She had not written her name in the settings yet.
        ("created", "", 64, &first),
        ("edited", "Ana Ruiz", 63, &longer),
        ("ai", "Claude", 41, &short),
        ("outside", "Ana Ruiz", 40, &now.clone()),
        ("synced", "Marcos Gil", 18, &longer),
        ("restored", "Ana Ruiz", 17, &now.clone()),
        ("edited", "Ana Ruiz", 2, &short),
        ("edited", "Ana Ruiz", 0, &now.clone()),
    ]
    .map(|(reason, author, days, text)| (reason, author, days, text.clone()));
    story
        .into_iter()
        .zip(1..)
        .map(|((reason, author, days, text), number)| Version {
            info: VersionInfo {
                number,
                id: format!("v{number}-{}", text.lang),
                at: updated - days * DAY,
                author: author.into(),
                fingerprint: fingerprint::of(&text),
                reason: reason.into(),
            },
            lang: text.lang,
            text,
        })
        .collect()
}

/// `?by_ai=1`: an AI changed a text of the person this morning, and wrote another one from nothing.
fn add_from_an_ai(items: &mut Vec<Stored>) {
    let at = now() - 900;
    let version = |number: u32, text: &ItemText| Version {
        info: VersionInfo {
            number,
            id: format!("v{number}-{}", text.lang),
            at,
            author: "Claude".into(),
            fingerprint: fingerprint::of(text),
            reason: "ai".into(),
        },
        lang: text.lang,
        text: text.clone(),
    };
    let letter = |s: &&mut Stored| s.item.path.slug == "respuesta-a-un-cliente";
    if let Some(stored) = items.iter_mut().find(letter)
        && let Some(text) = stored.texts.values().next().map(texts::as_an_ai_leaves_it)
    {
        let number = stored.versions.len() as u32 + 1;
        stored.versions.push(version(number, &text));
        stored.updated = at;
        stored.texts.insert(text.lang, text);
    }
    if let Some((item, text)) = texts::from_an_ai() {
        items.push(Stored {
            item,
            versions: vec![version(1, &text)],
            texts: BTreeMap::from([(text.lang, text)]),
            favorite: false,
            used: 0,
            updated: at,
            last: HashMap::new(),
            looked: vec![],
        });
    }
}

/// The library of the community answers, and there is another one that can only be read.
fn open_community(libraries: &mut Vec<LibraryInfo>, empty: bool) {
    let public = |owner: &str, repo: &str| {
        Some(RemoteInfo {
            url: format!("https://github.com/{owner}/{repo}"),
            host: "github.com".into(),
            owner: owner.into(),
            repo: repo.into(),
            visibility: Some(Visibility::Public),
            role: Some(Role::Read),
            whole_organization: false,
        })
    };
    for library in libraries.iter_mut().filter(|l| l.id == "community") {
        library.remote = public("larla", "community");
    }
    if !empty {
        let mut recipes = library(
            "recetas",
            "Recetas de la abuela",
            "Menús y recetas de una familia grande.",
            LibraryKind::Shared,
            "#a8541c",
        );
        recipes.can_edit = false;
        recipes.sync = SyncState::UpToDate { at: Some(now()) };
        recipes.remote = public("marcos-gil", "recetas");
        libraries.push(recipes);
    }
}

/// Two texts of the person to propose: a complete version of one of the community and one with a key inside.
fn to_propose(items: &[Stored]) -> Vec<Stored> {
    let original = items
        .iter()
        .find(|s| s.item.library == "community" && s.item.path.slug == "acta-reunion");
    let Some(original) = original else {
        return vec![];
    };
    let own = |slug: &str, change: &dyn Fn(&mut ItemText)| {
        let mut own = original.clone();
        own.item.library = "personal".into();
        own.item.path.slug = slug.into();
        own.favorite = false;
        own.used = 0;
        own.versions.clear();
        for text in own.texts.values_mut() {
            text.meta.score = None;
            text.meta.tested_with.clear();
            text.meta.tested_on = None;
            text.meta.tested_hash = None;
            text.meta.author = Some("Ana Ruiz".into());
            change(text);
        }
        own
    };
    let from = &original.item;
    vec![
        own("acta-corta", &|text| {
            text.meta.based_on = Some(library_core::BasedOn {
                title: text.meta.title.clone(),
                author: "Larla".into(),
                library: from.library.clone(),
                path: from.path.to_string(),
                fingerprint: fingerprint::of(text),
                license: None,
            });
            text.meta.title += if text.lang == Lang::Es {
                ", en una hoja"
            } else {
                ", on one page"
            };
            text.body = text.body.replace("600", "300");
        }),
        own("leer-facturas", &|text| {
            text.meta.title = "Leer facturas con mi cuenta".into();
            text.body += &format!("\n\nUsa esta clave: {KEY}\n");
        }),
        own("avisar-de-un-pago", &|text| {
            text.meta.title = "Avisar de un pago que falta".into();
            text.body += "\n\nSi hay dudas, que escriban a rosa.marin@correo.example.\n";
        }),
        by_an_ai(),
    ]
}

/// A skill that an AI wrote this morning and nobody has looked at.
pub fn by_an_ai() -> Stored {
    let mut text = ItemText {
        lang: Lang::Es,
        meta: library_core::Meta::new(ItemKind::Skill, "Preparar una oferta"),
        body: "1. Pregunta qué se ofrece, a quién y hasta cuándo.\n2. Escribe la oferta en \
               menos de cien palabras, con el precio al principio.\n3. Termina con lo que hay \
               que hacer para pedirla.\n\nNo prometas nada que no te hayan dicho."
            .into(),
    };
    text.meta.description = "Escribe una oferta corta y clara para un cliente.".into();
    text.meta.trigger = Some("Cuando alguien pida preparar una oferta.".into());
    text.meta.permissions = Some(vec![]);
    Stored {
        item: in_out::in_library("personal", ItemKind::Skill, "preparar-una-oferta"),
        versions: vec![Version {
            info: VersionInfo {
                number: 1,
                id: "v1-es".into(),
                at: now() - 3_600,
                author: "Claude".into(),
                fingerprint: fingerprint::of(&text),
                reason: "ai".into(),
            },
            lang: text.lang,
            text: text.clone(),
        }],
        texts: BTreeMap::from([(text.lang, text)]),
        favorite: false,
        used: 0,
        updated: now() - 3_600,
        last: HashMap::new(),
        looked: vec![],
    }
}
