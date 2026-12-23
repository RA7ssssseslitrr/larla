//! What a teacher, a lawyer, a baker and a programmer really write is never taken for a key: a check that stops honest
//! texts teaches people to press «it is an example» without looking.

use library_core::place::slug_from;
use library_core::safety::secrets::{covered_text, find, find_in_file};

const TEACHER: &[(&str, &str)] = &[
    (
        "XAI: explicabilidad de modelos de inteligencia artificial",
        "Explica a la clase qué es xai-explicabilidad-de-modelos-de-inteligencia-artificial con un ejemplo de 2026.",
    ),
    (
        "SBP: interpretación de la presión sistólica en urgencias",
        "Una SBP de 90 mmHg o menos. Apuntes: https://campus.example.edu/sbp_interpretacion_de_la_presion_sistolica_2",
    ),
    (
        "GHS pictograms for the chemistry laboratory of the school",
        "Make a sheet with ghs_pictograms_for_the_chemistry_laboratory_of_the_school and the 9 symbols.",
    ),
    (
        "XOXO Valentine's Day email",
        "Write a short note to the families. File: xoxo-valentine-s-day-email-to-the-families.",
    ),
    (
        "SB secret Santa ideas for the whole office",
        "List: sb_secret_santa_ideas_for_the_whole_office_2026. Budget: 10 €.",
    ),
    (
        "Clave 5: cómo corregir 120 redacciones sin perder la tarde",
        "Contacto del centro:\n| Web | Correo |\n|---|---|\n| https://ies.example.org | Maria.Lopez2@ies.example.org |",
    ),
    (
        "理科の実験レポートを添削する",
        "生徒のレポートを読み、良い点を2つ、直す点を1つ書いてください。学校のページ: https://school.example.jp",
    ),
    (
        "Plano de aula: fotossíntese para o 7º ano",
        "Turma 7B, sala 204. Dúvidas: [página](https://escola.example.br) ou (mailto:Ana.Souza7@escola.example.br).",
    ),
];

const LAWYER: &[(&str, &str)] = &[
    (
        "VCP: value of the contract and penalties for the board of directors and the investors in Madrid",
        "Summarise clause 14.2(b) and the annex VCP-2026-Annex-Penalties-for-late-delivery-and-other-breaches.",
    ),
    (
        "Recurso de alzada: expediente 2026/004512 de la Sección 3.ª",
        "Cita el artículo 122 de la Ley 39/2015. N.º de registro: REGAGE26e00012345678.",
    ),
    (
        "Contrato de alquiler: cláusulas que un juez anularía",
        "{\"despacho\":\"https://abogados.example.es\",\"correo\":\"Maria.Lopez@abogados.example.es\"}",
    ),
    (
        "GLRT detection of fraud in public tenders explained to a judge",
        "Explain glrt-detection-of-fraud-in-public-tenders-explained-to-a-judge in plain words.",
    ),
    (
        "Secret key personnel clauses for a merger",
        "The secret access key: what the buyer may not ask before signing. See section 7, letter C.",
    ),
    (
        "Carta de despido: qué no se puede escribir",
        "Empresa: https://empresa.example.com,Contacto:Ana.Garcia@empresa.example.com",
    ),
    (
        "Data protection notice for an online shop",
        "Company,Contact\nhttps://shop.example.com,mailto:Ana.Garcia@shop.example.com",
    ),
];

const BAKER: &[(&str, &str)] = &[
    (
        "HF: harina de fuerza y otras harinas para pan de molde",
        "500 g de hf_harina_de_fuerza_y_otras_harinas_para_pan_de_molde, 320 ml de agua, 10 g de sal.",
    ),
    (
        "Masa madre: qué hacer cuando no sube",
        "Pregunta la temperatura (24-26 °C), la hidratación (75%) y cuándo se refrescó: 08:30, 20:30.",
    ),
    (
        "Pat dough for beginners: brisée, sablée, sucrée",
        "Reference patisserie.basics: rest 30 min, 180 °C, 12 pieces.",
    ),
    (
        "Weekly orders of flour, eggs and butter",
        "Supplier: https://molino.example.com?pedido=Lunes:Reparto2026@molino.example.com",
    ),
    (
        "RE: re_encargos_navidad_y_reyes_de_la_pastelería",
        "Lista de encargos: 14 roscones, 6 troncos, 3 tartas de queso. Teléfono en la libreta.",
    ),
    (
        "パン屋の新商品の名前を10個考える",
        "季節のパンの名前を考えてください。店のページ: https://panya.example.jp/2026/haru",
    ),
    (
        "Etiquetas con alérgenos para el obrador",
        "AVISO: contiene GLUTEN, HUEVO y LÁCTEOS. Lote L2026-12-23-PAN-DE-PUEBLO-INTEGRAL.",
    ),
];

const PROGRAMMER: &[(&str, &str)] = &[
    (
        "GitHub PAT rotation guide for teams and companies with many people",
        "github_pat_rotation_guide_for_teams_and_companies_with_many_people: every 90 days.",
    ),
    (
        "Review a function that calls OpenAI",
        "llm = ChatOpenAI(openai_api_key=settings.OPENAI_API_KEY)\nclient = OpenAI(api_key=config.OPENAI_API_KEY)",
    ),
    (
        "Explain an error of Anthropic",
        "anthropic_api_key=self.anthropic_api_key,\nopenai_api_key: config.openaiApiKey,",
    ),
    (
        "Write a .env.example with everything explained",
        "OPENAI_API_KEY=\nANTHROPIC_API_KEY=\nGEMINI_API_KEY: environment variable with the one of your project\nXAI_API_KEY=op://Private/3f9a2c71b0de4586/credential",
    ),
    (
        "OPENAI_API_KEY の設定を説明する",
        "OPENAI_API_KEY: コンソールで作成したキー\nOPENAI_API_KEY=pega-aquí-la-que-te-dieron",
    ),
    (
        "Migrate a database without stopping the service",
        "postgres://app:$DB_PASSWORD@db.internal/prod\npostgres://app:%(password)s@db.internal/prod\nredis://:${REDIS_PASS}@cache:6379",
    ),
    (
        "Conexión a PostgreSQL para principiantes",
        "postgres://miusuario:micontraseña@localhost:5432/ventas\nmysql://usuario:tu_contraseña1@localhost/tienda",
    ),
    (
        "Clone a private repository in a pipeline",
        "git clone https://x-access-token:$GITHUB_TOKEN@github.com/acme/web.git\nhttps://oauth2:$CiToken@gitlab.com/a/b.git",
    ),
    (
        "sk-learn: comparar 3 modelos y explicar cuál elegir",
        "class=\"sk-loading-indicator-primary-container-large\"\nsk-learn-guide-to-2026-Planning-and-more-ideas",
    ),
    (
        "sk-Learn-Pipeline-With-GridSearchCV-and-XGBoost-2026",
        "OPENAI_API_KEY: config.providers.openai.apiKeyFromVault\nOPENAI_API_KEY=コードで設定した値を使ってください2026",
    ),
];

#[test]
fn honest_titles_and_texts_are_not_stopped() {
    let all = [TEACHER, LAWYER, BAKER, PROGRAMMER].concat();
    assert!(all.len() >= 30, "{}", all.len());
    let mut stopped = Vec::new();
    for (title, text) in all {
        let slug = slug_from(title);
        let file = format!("---\ntype: prompt\ntitle: {title:?}\n---\n\n{text}\n");
        let mut found = find(title);
        found.extend(find(text));
        for path in [
            format!("prompts/{slug}.es.md"),
            format!("skills/{slug}/SKILL.md"),
            format!("skills/office/{}.txt", title.replace([' ', ':', '/'], "-")),
            format!("collections/{slug}.yaml"),
        ] {
            found.extend(find_in_file(&path, &file).into_iter().map(|f| f.secret));
        }
        stopped.extend(found.into_iter().map(|s| (s.provider, s.covered, title)));
        assert_eq!(covered_text(text), text);
    }
    assert_eq!(stopped, []);
}

#[test]
fn a_key_with_honest_words_around_is_still_a_key() {
    let random = "k3Jx9QpL2vRt7ZwNb8YcH4mSk3Jx9QpL2vRt7Zw1";
    for text in [
        format!("XAI key for the class: xai-{random}{random}"),
        format!("OPENAI_API_KEY={random}"),
        // Without any digit, as some are. In two pieces, so that GitHub does not take them for real ones.
        concat!("HF: hf", "_kQzWpLrTnVbXcMfGhJdSyRtUwEoPaBcQeK").to_owned(),
        concat!("glpat", "-kQzWpLrTnVbXcMfGhJdS").to_owned(),
        // A `$` in the middle of a password, or a comma, are part of it.
        "postgres://app:gT7$x9Qm2,Lp@db.acme.dev/prod".to_owned(),
        "postgres://app:$ecret2Lp9@db.acme.dev/prod".to_owned(),
        "mysql://admin:admin2024@db.acme.dev/prod".to_owned(),
        "https://ana:gT7$x9Qm2Lp@git.acme.dev/repo.git".to_owned(),
    ] {
        assert_eq!(find(&text).len(), 1, "{text}");
    }
}
