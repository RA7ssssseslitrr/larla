//! Personal data that looks real. It warns; it never blocks.

use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use super::{Taken, pattern, secrets};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonalData {
    /// `email`, `phone`, `dni`, `nie`, `iban`, `card`, `curp`, `cuit`, `cpf`, `session_token`, `password`.
    pub kind: &'static str,
    pub covered: String,
    pub at: usize,
}

/// Every value of [`PersonalData::kind`].
pub const KINDS: &[&str] = &[
    "email",
    "phone",
    "dni",
    "nie",
    "iban",
    "card",
    "curp",
    "cuit",
    "cpf",
    "session_token",
    "password",
];

/// One per kind, the first time it appears.
pub fn find(text: &str) -> Vec<PersonalData> {
    let mut found: Vec<PersonalData> = Vec::new();
    let mut taken = Taken::default();
    // A secret key is reported as what it is, not also as a password.
    let mut keys_taken = false;
    for rule in RULES.iter() {
        let mut from = 0;
        while from <= text.len() {
            let Some(c) = rule.re.captures_at(text, from) else {
                break;
            };
            let Some(m) = c.get(1).map(|m| m.range()) else {
                break;
            };
            // The letter after the data can be the one before the next data.
            from = m.end.max(from + 1);
            while !text.is_char_boundary(from) {
                from += 1;
            }
            let Some(real) = (rule.real)(text, m) else {
                continue;
            };
            if rule.after_keys && !keys_taken {
                keys_taken = true;
                for r in secrets::ranges(text) {
                    if taken.is_free(&r) {
                        taken.take(r);
                    }
                }
            }
            if !taken.is_free(&real) {
                continue;
            }
            if !found.iter().any(|f| f.kind == rule.kind) {
                found.push(PersonalData {
                    kind: rule.kind,
                    covered: cover(&text[real.clone()]),
                    at: real.start,
                });
            }
            taken.take(real);
        }
    }
    found.sort_by_key(|f| f.at);
    found
}

/// The middle covered: `an•••@gmail.com`, `61•••••78`.
fn cover(data: &str) -> String {
    let letters: Vec<char> = data
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .collect();
    if let Some(at) = letters.iter().position(|&c| c == '@').filter(|&i| i > 0) {
        let start: String = letters[..at.min(2)].iter().collect();
        let site: String = letters[at..].iter().take(60).collect();
        return format!("{start}•••{site}");
    }
    if letters.len() <= 4 {
        return "••••".into();
    }
    let start: String = letters[..2].iter().collect();
    let end: String = letters[letters.len() - 2..].iter().collect();
    format!("{start}{}{end}", "•".repeat((letters.len() - 4).min(8)))
}

struct Rule {
    kind: &'static str,
    /// The first group is the data. What cannot be around it is part of the pattern.
    re: Regex,
    /// Whether the numbers add up, and the exact piece that is the data.
    real: fn(&str, Range<usize>) -> Option<Range<usize>>,
    after_keys: bool,
}

/// Not in the middle of a word or of a longer number.
const BEFORE: &str = "(?:^|[^0-9A-Za-z_])";
const AFTER: &str = "(?:[^0-9A-Za-z_]|$)";

static RULES: LazyLock<Vec<Rule>> = LazyLock::new(|| {
    let rule = |kind, re: String, real| Rule {
        kind,
        re: pattern(&re),
        real,
        after_keys: false,
    };
    vec![
        rule("email", r"([A-Za-z0-9._%+-]+@[0-9A-Za-z_.-]+)".into(), email),
        // With the country code (+34 612 345 678), Spanish numbers of 9 digits, Brazilian mobiles with their area
        // code in brackets, and Japanese numbers with their hyphens.
        rule(
            "phone",
            format!(
                r"(?:^|[^0-9A-Za-z_+])(\+[1-9][0-9]{{0,2}}[\s.-]?(?:\(?[0-9]{{1,4}}\)?[\s.-]?){{2,5}}[0-9]{{2,4}}|[6789][0-9]{{2}}(?:[\s.-]?[0-9]{{2,3}}){{2,3}}|[6789][0-9]{{8}}|\([1-9][0-9]\) ?9[0-9]{{4}}-?[0-9]{{4}}|0[0-9]{{1,4}}{HYPHEN}[0-9]{{1,4}}{HYPHEN}[0-9]{{4}}){AFTER}"
            ),
            phone,
        ),
        rule("dni", format!(r"{BEFORE}([0-9]{{8}}[\s-]?[A-Za-z]){AFTER}"), |t, r| {
            let clean = compact(&t[r.clone()]);
            dni(&clean[..8], &clean[8..]).then_some(r)
        }),
        rule("nie", format!(r"{BEFORE}([XYZxyz][\s-]?[0-9]{{7}}[\s-]?[A-Za-z]){AFTER}"), |t, r| {
            let clean = compact(&t[r.clone()]);
            let first = match clean.as_bytes().first() {
                Some(b'X') => '0',
                Some(b'Y') => '1',
                _ => '2',
            };
            dni(&format!("{first}{}", &clean[1..8]), &clean[8..]).then_some(r)
        }),
        rule("iban", format!(r"{BEFORE}([A-Z]{{2}}[0-9]{{2}}(?: ?[A-Z0-9]{{4}}){{2,7}}(?: ?[A-Z0-9]{{1,4}})?){AFTER}"), iban),
        rule(
            "card",
            r"(?:^|[^0-9A-Za-z_-])((?:[0-9]{4}[ -]){3}[0-9]{1,7}|3[47][0-9]{2}[ -][0-9]{6}[ -][0-9]{5}|[0-9]{13,19})(?:[^0-9A-Za-z_-]|$)".into(),
            card,
        ),
        rule(
            "curp",
            format!(
                r"{BEFORE}([A-Z][AEIOUX][A-Z]{{2}}[0-9]{{2}}(?:0[1-9]|1[0-2])(?:0[1-9]|[12][0-9]|3[01])[HM](?:AS|BC|BS|CC|CL|CM|CS|CH|DF|DG|GT|GR|HG|JC|MC|MN|MS|NT|NL|OC|PL|QT|QR|SP|SL|SR|TC|TS|TL|VZ|YN|ZS|NE)[B-DF-HJ-NP-TV-Z]{{3}}[A-Z0-9][0-9]){AFTER}"
            ),
            |_, r| Some(r),
        ),
        rule("cuit", format!(r"{BEFORE}((?:20|23|24|27|30|33|34)-?[0-9]{{8}}-?[0-9]){AFTER}"), |t, r| {
            cuit(&t[r.clone()]).then_some(r)
        }),
        // Without its dots it is only a number of 11 digits: it counts when the text says what it is.
        rule("cpf", format!(r"{BEFORE}([0-9]{{3}}\.[0-9]{{3}}\.[0-9]{{3}}-[0-9]{{2}}){AFTER}"), |t, r| {
            cpf(&t[r.clone()]).then_some(r)
        }),
        rule("cpf", format!(r"(?i)(?-u:\b)CPF[^0-9\n]{{0,12}}([0-9]{{11}}){AFTER}"), |t, r| cpf(&t[r.clone()]).then_some(r)),
        // One of them can also be the key of a whole database, and that one was already found as a key.
        Rule {
            after_keys: true,
            ..rule(
                "session_token",
                r"(?-u:\b)(eyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,})".into(),
                |t, r| {
                    let signature = t[r.clone()].rsplit('.').next().unwrap_or_default();
                    // The token that every guide about this format shows.
                    let known = signature.starts_with("SflKxwRJSMeKKF2QT4");
                    (!known && !secrets::looks_like_example(signature)).then_some(r)
                },
            )
        },
        Rule {
            after_keys: true,
            ..rule(
                "password",
                r#"(?i)(?:api[_-]?key|secret|token|password|passwd|contrase[ñn]a|clave|senha|chave|パスワード|暗証番号)["']?\s*[:=：]\s*["']?([A-Za-z0-9_\-/+=.!@#$%]{12,})"#.into(),
                |t, r| {
                    let v = &t[r.clone()];
                    let mixed = v.bytes().any(|b| b.is_ascii_digit()) && v.bytes().any(|b| b.is_ascii_alphabetic());
                    (mixed && !v.contains("://") && !secrets::looks_like_example_from(v, 3.3)).then_some(r)
                },
            )
        },
    ]
});

/// The hyphens people write in a phone number, also from a Japanese keyboard.
const HYPHEN: &str = r"[-\x{2010}\x{2011}\x{2012}\x{2013}\x{2212}\x{FF0D}\x{30FC}]";

fn digits(s: &str) -> String {
    s.chars().filter(char::is_ascii_digit).collect()
}

fn compact(s: &str) -> String {
    s.chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_uppercase()
}

/// The same digit again and again: a made up number.
fn repeated(digits: &str) -> bool {
    let mut bytes = digits.bytes();
    bytes.next().is_none_or(|first| bytes.all(|b| b == first))
}

fn email(text: &str, r: Range<usize>) -> Option<Range<usize>> {
    /// Addresses of the examples of any guide.
    static EXAMPLE: LazyLock<Regex> = LazyLock::new(|| {
        pattern(concat!(
            r"(?i)(?:^|\.)(?:(?:example|ejemplo|exemplo)\.[a-z.]+|test|invalid|localhost",
            r"|(?:tudominio|tuempresa|miempresa|suaempresa|seudominio|minhaempresa|yourcompany|yourdomain|mycompany)\.[a-z.]+",
            r"|empresa\.(?:com|es|com\.br)|dominio\.(?:com|es|com\.br)|correo\.(?:com|es)|(?:company|domain|email|mail)\.com)$",
        ))
    });
    // The dot of the end of the sentence is not part of the address.
    let whole = text[r.clone()].trim_end_matches(['.', '-']);
    let (name, site) = whole.split_once('@')?;
    let (rest, top) = site.rsplit_once('.')?;
    let labels_ok = rest
        .split('.')
        .all(|l| !l.is_empty() && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    let top_ok = top.len() >= 2 && top.bytes().all(|b| b.is_ascii_alphabetic());
    // `icon@2x.png` is a picture and `git@github.com` the address of a repository.
    let is_file = ["png", "jpg", "jpeg", "gif", "svg", "webp", "avif"]
        .contains(&top.to_ascii_lowercase().as_str());
    let is_machine = ["git", "noreply", "no-reply"].contains(&name.to_ascii_lowercase().as_str());
    (labels_ok && top_ok && !is_file && !is_machine && !EXAMPLE.is_match(site))
        .then_some(r.start..r.start + whole.len())
}

fn phone(text: &str, r: Range<usize>) -> Option<Range<usize>> {
    let written = &text[r.clone()];
    let d = digits(written);
    let last = |n: usize| &d[d.len().saturating_sub(n)..];
    let real = if written.starts_with('+') {
        (9..=15).contains(&d.len()) && !repeated(last(7))
    } else if written.starts_with('(') {
        !repeated(last(8)) && last(8) != "12345678"
    } else if written.starts_with('0') {
        // Mobiles have 11 digits and the rest 10. The free ones (0120, 0800) belong to companies.
        let mobile = ["070", "080", "090", "050"]
            .iter()
            .any(|p| d.starts_with(p));
        let free = d.starts_with("0120") || d.starts_with("0800");
        d.len() == if mobile { 11 } else { 10 }
            && !d.starts_with("00")
            && !free
            && last(8) != "12345678"
            && !repeated(last(8))
    } else {
        // `…/issues/1#comment-663355987` and `1.2.840.113549` are not numbers to call.
        let in_address = text[..r.start].ends_with(['-', '/', '#', '.']);
        d.len() == 9 && !in_address && !repeated(&d[1..])
    };
    real.then_some(r)
}

fn dni(number: &str, letter: &str) -> bool {
    const LETTERS: &[u8] = b"TRWAGMYFPDXBNJZSQVHLCKE";
    number
        .parse::<usize>()
        .is_ok_and(|n| letter.as_bytes() == [LETTERS[n % 23]])
}

/// How long the account numbers of each country are (IBAN registry).
const IBAN_LENGTHS: &str = "AD24AE23AL28AT20AZ28BA20BE16BG22BH22BI27BR29BY28CH21CR22CY28CZ24DE22DJ27DK18DO28EE20EG29ES24FI18FK18FO18\
FR27GB22GE22GI23GL18GR27GT28HN28HR21HU28IE22IL23IQ23IS26IT27JO30KW30KZ20LB28LC32LI21LT20LU20LV21LY25MC27MD24ME22MK19MN20MR27\
MT31MU30NI28NL18NO15OM23PK24PL28PS29PT25QA29RO24RS22RU33SA24SC31SD18SE24SI19SK24SM27SO23ST25SV28TL23TN24TR26UA29VA22VG24XK20YE30";

fn iban(text: &str, r: Range<usize>) -> Option<Range<usize>> {
    let written = &text[r.clone()];
    let length: usize = IBAN_LENGTHS
        .as_bytes()
        .chunks(4)
        .find(|c| written.as_bytes().starts_with(&c[..2]))
        .and_then(|c| std::str::from_utf8(&c[2..]).ok()?.parse().ok())?;
    // The words after the number can look like one more group: only the letters that the country uses count.
    let end = written
        .char_indices()
        .filter(|(_, c)| *c != ' ')
        .nth(length - 1)
        .map(|(i, _)| i + 1)?;
    if written[end..].starts_with(|c: char| c != ' ') {
        return None;
    }
    let clean = compact(&written[..end]);
    let rest = clean[4..]
        .bytes()
        .chain(clean[..4].bytes())
        .fold(0u32, |rest, b| match b {
            b'0'..=b'9' => (rest * 10 + u32::from(b - b'0')) % 97,
            _ => (rest * 100 + u32::from(b - b'A') + 10) % 97,
        });
    (rest == 1).then_some(r.start..r.start + end)
}

fn card(text: &str, r: Range<usize>) -> Option<Range<usize>> {
    /// The ones that payment companies publish for tests.
    const TESTS: &[&str] = &[
        "4111111111111111",
        "4242424242424242",
        "5555555555554444",
        "4000056655665556",
        "378282246310005",
        "371449635398431",
        "4012888888881881",
        "5105105105105100",
        "6011111111111117",
        "4000002500003155",
        "4000000000000002",
        "4000000000009995",
    ];
    let d = digits(&text[r.clone()]);
    // The start and the length that cards have: a date in milliseconds or the code of a book are not cards.
    let shape = match d.len() {
        13 => d.starts_with('4'),
        14 => d.starts_with('3'),
        15 => d.starts_with("34") || d.starts_with("37"),
        16..=19 => d.starts_with(['2', '3', '4', '5', '6']),
        _ => false,
    };
    let sum: u32 = d
        .bytes()
        .rev()
        .enumerate()
        .map(|(i, b)| {
            let n = u32::from(b - b'0');
            match i % 2 {
                0 => n,
                _ if n > 4 => n * 2 - 9,
                _ => n * 2,
            }
        })
        .sum();
    (shape && sum.is_multiple_of(10) && !repeated(&d) && !TESTS.contains(&d.as_str())).then_some(r)
}

fn cuit(written: &str) -> bool {
    let d: Vec<u32> = written.chars().filter_map(|c| c.to_digit(10)).collect();
    let [body @ .., check] = d.as_slice() else {
        return false;
    };
    let sum: u32 = body
        .iter()
        .zip([5, 4, 3, 2, 7, 6, 5, 4, 3, 2])
        .map(|(n, w)| n * w)
        .sum();
    let expected = match 11 - sum % 11 {
        11 => 0,
        10 => 9,
        n => n,
    };
    d.len() == 11 && *check == expected
}

fn cpf(written: &str) -> bool {
    let written = digits(written);
    let d: Vec<u32> = written.chars().filter_map(|c| c.to_digit(10)).collect();
    // The numbers of every example, which add up.
    if d.len() != 11
        || repeated(&written)
        || ["12345678909", "11144477735"].contains(&written.as_str())
    {
        return false;
    }
    let check = |n: usize| {
        let sum: u32 = d[..n]
            .iter()
            .zip((2..=n as u32 + 1).rev())
            .map(|(d, w)| d * w)
            .sum();
        sum * 10 % 11 % 10
    };
    check(9) == d[9] && check(10) == d[10]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<&'static str> {
        find(text).iter().map(|f| f.kind).collect()
    }

    #[test]
    fn warns_about_real_data_and_covers_it() {
        let text = "Escribe a ana.garcia@gmail.com o al 612 345 678. DNI 12345678Z. IBAN ES91 2100 0418 4502 0005 1332. Tarjeta 4539 1488 0343 6467.";
        let found = find(text);
        assert_eq!(kinds(text), ["email", "phone", "dni", "iban", "card"]);
        assert_eq!(found[0].covered, "an•••@gmail.com");
        assert_eq!(found[1].covered, "61•••••••78");
        assert!(found.iter().all(|f| !f.covered.contains("345 678")));
        assert_eq!(&text[found[2].at..found[2].at + 9], "12345678Z");
    }

    #[test]
    fn numbers_of_each_country() {
        for (text, kind) in [
            ("+34 612 345 678", "phone"),
            ("+55 11 98234-5671", "phone"),
            ("(11) 98234-5671", "phone"),
            ("+81 90 1234 5679", "phone"),
            ("電話は090-8234-5671です", "phone"),
            ("03-3456-7891", "phone"),
            ("携帯：080‐2345‐6712", "phone"),
            ("X1234567L", "nie"),
            ("y-1234567-x", "nie"),
            ("GB82 WEST 1234 5698 7654 32", "iban"),
            ("DE89370400440532013000", "iban"),
            ("ES91 2100 0418 4502 0005 1332 DNI", "iban"),
            ("3714-496353-98432", ""),
            ("GOMC890315HDFRRL09", "curp"),
            ("20-12345678-6", "cuit"),
            ("CPF 529.982.247-25", "cpf"),
            ("cpf: 52998224725", "cpf"),
            (
                "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJhbmEifQ.k3Jx9QpL2vRt7ZwNb8YcH4mS",
                "session_token",
            ),
            ("contraseña: Tq7#mLp29xWz4", "password"),
            ("senha = Tq7mLp29xWz4Rk", "password"),
            ("パスワード：Tq7mLp29xWz4Rk", "password"),
        ] {
            let expected: Vec<&str> = [kind].into_iter().filter(|k| !k.is_empty()).collect();
            assert_eq!(kinds(text), expected, "{text}");
        }
        assert!(KINDS.len() == RULES.len() - 1 && RULES.iter().all(|r| KINDS.contains(&r.kind)));
    }

    #[test]
    fn examples_and_other_numbers_are_not_personal_data() {
        for text in [
            "soporte@example.com, usuario@tuempresa.com, DNI 12345678A (wrong letter), 4111 1111 1111 1111",
            "nombre@exemplo.com.br, voce@suaempresa.com.br, taro@example.co.jp",
            "Cuesta 1500 euros en 2026, código postal 28013, versión 2.3.4",
            "git@github.com:acme/repo.git and icon@2x.png and a@b and @user and user@host_name.com1",
            "600 000 000, +34 600 000 000, (11) 99999-9999, (11) 91234-5678",
            "090-1234-5678, 03-1234-5678, 090-0000-0000, 0120-345-678, 2026-12-22, 01-12-2026",
            "612 345 678 901 234, +0 1234 567 890",
            "https://example.com/issues/449#issuecomment-663355987, #735511713, 1.2.840.113549.1.1",
            "ES91 2100 0418 4502 0005 1333 (wrong)",
            "ISBN 9788437604947, 1764979200000 ms, 1234567890123456",
            "123.456.789-09, 111.444.777-35, 111.111.111-11, 529.982.247-26, 192.168.100.120",
            "The number 52998224725 alone does not say what it is",
            "20-12345678-5",
            "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c",
            "password: your-password-here, token = process.env.TOKEN, clave: xxxxxxxxxxxx1",
            "",
        ] {
            assert_eq!(kinds(text), [""; 0], "{text}");
        }
    }

    #[test]
    fn one_per_kind_and_keys_are_not_passwords() {
        assert_eq!(kinds("ana@gmail.com, eva@gmail.com"), ["email"]);
        assert_eq!(find("eva@gmail.com ana@gmail.com")[0].at, 0);
        assert_eq!(
            kinds("token=ghp_aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY3zA5"),
            [""; 0]
        );
    }

    #[test]
    fn hostile_text_does_not_break_it() {
        for text in [
            "@",
            "a@",
            "@.",
            "a@.",
            "a@b.",
            "a@-.co",
            "é@é.és",
            "ñ612345678ñ",
            "+++++34",
            "ES",
            "X",
            "((((",
        ] {
            find(text);
            find(&text.repeat(50));
        }
        assert_eq!(kinds("El 612345678ñ"), ["phone"]);
    }
}
