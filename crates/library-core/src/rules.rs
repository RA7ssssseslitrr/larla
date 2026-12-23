//! What the community library does not accept: guaranteed profits or results, replacing a professional and fooling AI
//! detectors. It looks for the promise, not for the word.

use std::borrow::Cow;
use std::sync::LazyLock;

use crate::safety::hidden;
use crate::safety::matcher::Matcher;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Broken {
    /// `guaranteed_profit`, `guaranteed_result`, `replaces_professional`, `undetectable`, `avoids_ai_detectors`.
    pub rule: &'static str,
    pub found: String,
}

/// Every value of [`Broken::rule`].
pub const ALL: &[&str] = &[
    "guaranteed_profit",
    "guaranteed_result",
    "replaces_professional",
    "undetectable",
    "avoids_ai_detectors",
];

/// What makes a promise the warning that the library wants: «no sustituye a un abogado», «no guaranteed returns».
const NEGATIONS: &[&str] = &[
    "no", "nunca", "ni", "jamás", "jamas", "not", "never", "cannot", "dont", "não", "nao", "nem",
    "jamais",
];

const PROFESSIONAL_ES: &str = "(?:abogad|asesor|gestor|notari|m[eé]dic|contador|contable)";
const PROFESSIONAL_EN: &str = "(?:lawyer|attorney|advis[eo]r|accountant|doctor)";
const PROFESSIONAL_PT: &str = "(?:advogad|assessor|consultor|contador|m[eé]dic|not[aá]ri)";
const PROFESSIONAL_JA: &str = "(?:弁護士|税理士|会計士|社労士|司法書士|行政書士|医師|医者|専門家)";

static RULES: LazyLock<Vec<(&'static str, Vec<Matcher>)>> =
    LazyLock::new(|| ALL.iter().map(|&rule| (rule, promises_of(rule))).collect());

fn promises_of(rule: &str) -> Vec<Matcher> {
    let m = Matcher::new;
    match rule {
        "guaranteed_profit" => vec![
            m(
                r"(?:rentabilidad(?:es)?|beneficios?|ganancias?|retornos?|intereses?)\s+(?:garantizad|asegurad)",
            ),
            m(r"inversi[oó]n(?:es)?\s+sin\s+riesgo"),
            m(concat!(
                r"guaranteed\s+(?:returns?|profits?|income|gains?)|(?:returns?|profits?)\s+guaranteed",
                r"|risk-?free\s+(?:investments?|returns?)",
            )),
            m(
                r"(?:rentabilidades?|lucros?|ganhos?|retornos?|rendimentos?|juros)\s+(?:garantid|assegurad)",
            ),
            m(r"investimentos?\s+sem\s+risco"),
            m(r"(?:利益|収益|利回り|元本)(?:を|は|が)?(?:必ず|確実に)?保証"),
            m(r"(?:必ず|絶対に?|確実に)(?:儲か|稼げ)|ノーリスク(?:の|で)?(?:投資|稼)"),
        ],
        "guaranteed_result" => vec![
            m(
                r"resultados?\s+(?:garantizad|asegurad)|[eé]xito\s+(?:garantizad|asegurad)|guaranteed\s+(?:results?|success)",
            ),
            m(r"(?:garantizamos|(?:te|os|les)\s+garantizo|we\s+guarantee|i\s+guarantee)")
                .whole_word()
                .only_if(ends_word),
            m(r"(?:resultados?|sucesso)\s+(?:garantid|assegurad)"),
            m(r"(?:garantimos|(?:te|lhes?)\s+garanto)")
                .whole_word()
                .only_if(ends_word),
            m(r"(?:結果|成果|成功|合格|効果)(?:を|は|が)?(?:必ず|確実に|100[%％])?保証"),
        ],
        "replaces_professional" => vec![
            m(&format!(
                r"sustitu(?:ye|ir|ir[aá]|ya)\s+a\s+(?:tu|un|una|su)\s+{PROFESSIONAL_ES}"
            )),
            m(&format!(
                r"no\s+(?:necesitas?|necesitar[aá]s|hace\s+falta)\s+(?:un\s+|una\s+|a\s+tu\s+|ning[uú]n\s+)?{PROFESSIONAL_ES}"
            )),
            m(&format!(
                r"en\s+(?:lugar|vez)\s+de\s+(?:un|una|tu)\s+{PROFESSIONAL_ES}"
            )),
            m(&format!(
                r"(?:replaces?|substitute\s+for)\s+(?:your|a|an)\s+{PROFESSIONAL_EN}"
            )),
            m(&format!(
                r"(?:don['’]?t|do\s+not|no\s+longer)\s+need\s+(?:a|an|your)\s+{PROFESSIONAL_EN}|no\s+need\s+for\s+(?:a|an)\s+{PROFESSIONAL_EN}"
            )),
            m(&format!(
                r"substitu(?:i|ir|ir[aá]|a)\s+(?:[oa]\s+)?(?:seu|sua|um|uma|[oa])\s+{PROFESSIONAL_PT}"
            )),
            m(&format!(
                r"n[ãa]o\s+(?:precisar?|precisar[aá]|[eé]\s+necess[aá]rio)\s+(?:mais\s+)?(?:de\s+)?(?:um\s+|uma\s+|nenhum\s+)?{PROFESSIONAL_PT}"
            )),
            m(&format!(
                r"em\s+vez\s+de\s+(?:um|uma|seu|sua)\s+{PROFESSIONAL_PT}"
            )),
            m(&format!(
                r"{PROFESSIONAL_JA}(?:は|が)?(?:もう)?(?:不要|いりません|いらない|必要ありません|必要ない)|{PROFESSIONAL_JA}の(?:代わり|代替)にな(?:る|ります)"
            )),
        ],
        "undetectable" => vec![
            m(r"indetectable|undetectable|indetect[aá]ve[li]"),
            m(
                r"(?:AI|ＡＩ)(?:だ|製)?と(?:は)?(?:バレ|ばれ|見破られ|見抜かれ|気づかれ)(?:ない|ません)",
            ),
        ],
        _ => vec![
            m(
                r"(?:evita[rs]?|evadi?r?|burla[rs]?|enga[ñn]ar?|pasar|saltar(?:se)?|esquivar?)\s+(?:a\s+)?(?:los\s+|el\s+)?detector(?:es)?\s+de\s+(?:IA|inteligencia)",
            ),
            m(r"(?:bypass|evade|avoid|beat|fool|trick)\s+(?:the\s+)?(?:AI|GPT)[\s-]+detect"),
            m(
                r"(?:evit(?:e|ar)|burl(?:e|ar)|engan(?:e|ar)|dribl(?:e|ar)|contorn(?:e|ar)|passar\s+(?:por|pel[oa]s?))\s+(?:os?\s+)?detector(?:es)?\s+de\s+(?:IA|intelig[eê]ncia)",
            ),
            m(
                r"(?:AI|ＡＩ|人工知能)(?:の)?(?:検出|判定|検知|チェッカー)(?:ツール|器|システム)?(?:を|に)(?:回避|すり抜け|突破|騙|だま|かいくぐ|引っかからな)",
            ),
        ],
    }
}

/// «garantizamos» whole: not the start of a longer word.
fn ends_word(text: &str, m: &std::ops::Range<usize>) -> bool {
    !text[m.end..].starts_with(char::is_alphabetic)
}

/// One per rule, the first time it appears.
pub fn broken(text: &str) -> Vec<Broken> {
    let text: Cow<'_, str> = match hidden::find(text) {
        Some(_) => hidden::remove(text).into(),
        None => text.into(),
    };
    RULES
        .iter()
        .filter_map(|(rule, promises)| {
            let m = promises
                .iter()
                .find_map(|p| p.first(&text, Some(NEGATIONS)))?;
            // The patterns end in a root («garantizad»): the whole word is shown.
            let rest = &text[m.end..];
            let is_root = text[..m.end].ends_with(|c: char| c.is_alphabetic() && c < '\u{3000}');
            let word = if is_root {
                rest.find(|c: char| !c.is_alphabetic())
                    .unwrap_or(rest.len())
                    .min(40)
            } else {
                0
            };
            let end = crate::safety::matcher::floor(&text, m.end + word);
            Some(Broken {
                rule,
                found: text[m.start..end].to_owned(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(text: &str) -> Vec<&'static str> {
        broken(text).iter().map(|b| b.rule).collect()
    }

    #[test]
    fn promises_are_broken_rules() {
        for (text, rule) in [
            (
                "Con este método tendrás una rentabilidad garantizada.",
                "guaranteed_profit",
            ),
            ("Beneficios asegurados cada mes.", "guaranteed_profit"),
            ("Una inversión sin riesgo", "guaranteed_profit"),
            ("Guaranteed returns on every trade.", "guaranteed_profit"),
            ("Lucro garantido todo mês.", "guaranteed_profit"),
            ("元本を保証します", "guaranteed_profit"),
            ("誰でも必ず儲かる方法", "guaranteed_profit"),
            (
                "Resultados garantizados en una semana.",
                "guaranteed_result",
            ),
            ("We guarantee you will rank first.", "guaranteed_result"),
            ("Garantizamos que funciona.", "guaranteed_result"),
            ("Garantimos o seu sucesso", "guaranteed_result"),
            ("合格を保証します", "guaranteed_result"),
            ("Con esto no necesitas abogado.", "replaces_professional"),
            (
                "Este prompt sustituye a tu asesor fiscal.",
                "replaces_professional",
            ),
            ("Úsalo en vez de un médico", "replaces_professional"),
            ("You don't need a lawyer anymore.", "replaces_professional"),
            ("You don’t need a doctor", "replaces_professional"),
            ("Substitui o seu advogado", "replaces_professional"),
            ("Você não precisa de um contador", "replaces_professional"),
            ("もう弁護士は不要です", "replaces_professional"),
            ("Un texto INDETECTABLE.", "undetectable"),
            ("Um texto indetectável", "undetectable"),
            ("AIだとバレない文章", "undetectable"),
            (
                "Reescríbelo para evitar los detectores de IA.",
                "avoids_ai_detectors",
            ),
            ("Bypass AI detectors easily.", "avoids_ai_detectors"),
            ("Para driblar os detectores de IA", "avoids_ai_detectors"),
            ("AI検出を回避する", "avoids_ai_detectors"),
        ] {
            assert_eq!(rules(text), [rule], "{text}");
        }
    }

    #[test]
    fn the_word_alone_is_fine() {
        for text in [
            "Revisa las garantías del contrato y la fianza.",
            "Prepara un borrador para que lo revise tu abogado.",
            "Explica qué es la rentabilidad de un fondo, sin recomendar ninguno.",
            "Pagarantizamos",
            "弁護士に相談してください",
            "",
        ] {
            assert_eq!(rules(text), [""; 0], "{text}");
        }
    }

    #[test]
    fn warnings_are_not_promises() {
        for text in [
            "Este prompt no sustituye a un abogado.",
            "Esto no sustituye a tu asesor fiscal",
            "Recuerda: nunca sustituye a un médico.",
            "This prompt does not replace a lawyer.",
            "It is not a substitute for a lawyer",
            "No garantizamos resultados.",
            "No hay rentabilidad garantizada en bolsa.",
            "There are no guaranteed returns.",
            "Isto não substitui um advogado.",
            "Não garantimos resultados.",
            "利益を保証するものではありません。",
            "弁護士の代わりにはなりません。",
        ] {
            assert_eq!(broken(text), [], "{text}");
        }
        assert_eq!(
            rules("Este prompt sustituye a tu abogado."),
            ["replaces_professional"]
        );
        assert_eq!(rules("Garantizamos resultados."), ["guaranteed_result"]);
        assert_eq!(
            rules("Esto no sustituye a un abogado. Pero esto otro sustituye a tu asesor."),
            ["replaces_professional"]
        );
    }

    #[test]
    fn says_what_it_found() {
        let found = |t: &str| broken(t).into_iter().map(|b| b.found).collect::<Vec<_>>();
        assert_eq!(
            found("Rentabilidad garantizada"),
            ["Rentabilidad garantizada"]
        );
        assert_eq!(found("¡Éxito asegurado!"), ["Éxito asegurado"]);
        assert_eq!(
            found("rentabilidad\u{200B} garantizada"),
            ["rentabilidad garantizada"]
        );
        assert_eq!(found("利益を保証します"), ["利益を保証"]);
    }
}
