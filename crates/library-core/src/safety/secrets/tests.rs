//! Each rule with a key of its shape, and the examples that are not keys.

use super::*;

/// Letters that look random and are always the same, so that a test never fails by chance.
fn random(n: usize, letters: &str) -> String {
    let letters: Vec<char> = letters.chars().collect();
    let mut x: u64 = 0x2545_F491_4F6C_DD1D;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            letters[(x % letters.len() as u64) as usize]
        })
        .collect()
}
const ALL: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const HEX: &str = "0123456789abcdef";
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
fn all(n: usize) -> String {
    random(n, ALL)
}
fn hex(n: usize) -> String {
    random(n, HEX)
}

fn providers(text: &str) -> Vec<&'static str> {
    find(text).iter().map(|s| s.provider).collect()
}

fn keys() -> Vec<(String, &'static str)> {
    vec![
        (format!("sk-ant-api03-{}AA", all(93)), "Anthropic API key"),
        (format!("sk-ant-admin01-{}AA", all(93)), "Anthropic API key"),
        (
            format!("sk-ant-oat01-{}", all(90)),
            "Anthropic access token",
        ),
        (format!("sk-or-v1-{}", hex(64)), "OpenRouter API key"),
        (
            format!("sk-proj-{}T3BlbkFJ{}", all(74), all(74)),
            "OpenAI API key",
        ),
        (format!("sk-{}", hex(32)), "OpenAI API key"),
        (format!("ghp_{}", all(36)), "GitHub token"),
        (format!("gho_{}", all(36)), "GitHub token"),
        (format!("ghs_{}", all(36)), "GitHub token"),
        (
            format!("github_pat_{}_{}", all(22), all(59)),
            "GitHub token",
        ),
        (format!("glpat-{}", all(20)), "GitLab token"),
        ("AKIAIOSFODNN7EXAMPLF".into(), "AWS access key"),
        (format!("AKIA{}", random(16, UPPER)), "AWS access key"),
        (
            format!("aws_secret_access_key = \"{}\"", all(40)),
            "AWS secret key",
        ),
        (format!("AccountKey={}==", all(86)), "Azure account key"),
        (
            // `{"role":"service_role"}`
            format!(
                "eyJhbGciOiJIUzI1NiJ9.eyJyb2xlIjoic2VydmljZV9yb2xlIn0.{}",
                all(43)
            ),
            "Supabase service_role key",
        ),
        (format!("AIza{}", all(35)), "Google API key"),
        (format!("AQ.Ab8RN6{}", all(44)), "Google Gemini API key"),
        (format!("ya29.{}", all(60)), "Google access token"),
        (format!("GOCSPX-{}", all(28)), "Google client secret"),
        (
            format!("xoxb-{}-{}", random(12, "0123456789"), all(24)),
            "Slack token",
        ),
        (
            format!(
                "https://hooks.slack.com/services/T024BE7LD/B024BE7LH/{}",
                all(24)
            ),
            "Slack webhook",
        ),
        (
            format!("https://hooks.slack.com/triggers/{}", all(46)),
            "Slack webhook",
        ),
        (
            format!(
                "https://discord.com/api/webhooks/{}/{}",
                random(18, "0123456789"),
                all(68)
            ),
            "Discord webhook",
        ),
        (
            format!("M{}.{}.{}", all(23), all(6), all(38)),
            "Discord bot token",
        ),
        (
            format!("{}:AA{}", random(10, "0123456789"), all(33)),
            "Telegram bot token",
        ),
        (format!("sk_live_{}", all(24)), "Stripe key"),
        (format!("hf_{}", all(34)), "Hugging Face token"),
        (format!("npm_{}", all(36)), "npm token"),
        (format!("pypi-AgEIcHlwaS5vcmc{}", all(60)), "PyPI token"),
        (format!("SG.{}.{}", all(22), all(43)), "SendGrid API key"),
        (format!("SK{}", hex(32)), "Twilio API key"),
        (format!("key-{}", hex(32)), "Mailgun API key"),
        (format!("xkeysib-{}-{}", hex(64), all(16)), "Brevo API key"),
        (format!("re_{}_{}", all(8), all(24)), "Resend API key"),
        (format!("gsk_{}", all(52)), "Groq API key"),
        (format!("xai-{}", all(80)), "xAI API key"),
        (format!("fw_{}", all(24)), "Fireworks API key"),
        (
            format!("{}-{}-4586-a7c1-{}:fx", hex(8), hex(4), hex(12)),
            "DeepL API key",
        ),
        (format!("r8_{}", all(37)), "Replicate API key"),
        (format!("pplx-{}", all(48)), "Perplexity API key"),
        (
            format!("csk-{}", random(48, "abcdefghijklmnopqrstuvwxyz0123456789")),
            "Cerebras API key",
        ),
        (format!("tvly-{}", all(32)), "Tavily API key"),
        (format!("pcsk_{}_{}", all(5), all(63)), "Pinecone API key"),
        (
            format!("lsv2_pt_{}_{}", hex(32), hex(10)),
            "LangSmith API key",
        ),
        (format!("ntn_{}", all(46)), "Notion API key"),
        (format!("pat{}.{}", all(14), hex(64)), "Airtable token"),
        (format!("lin_api_{}", all(40)), "Linear API key"),
        (format!("figd_{}", all(40)), "Figma token"),
        (format!("ATATT3{}", all(180)), "Atlassian token"),
        (format!("PMAK-{}-{}", hex(24), hex(34)), "Postman API key"),
        (format!("shpat_{}", hex(32)), "Shopify token"),
        (format!("sbp_{}", hex(40)), "Supabase key"),
        (format!("sb_secret_{}", all(31)), "Supabase key"),
        (format!("vcp_{}", all(56)), "Vercel token"),
        (format!("cfut_{}{}", all(40), hex(8)), "Cloudflare token"),
        (format!("dop_v1_{}", hex(64)), "DigitalOcean token"),
        (format!("dapi{}", hex(32)), "Databricks token"),
        (format!("glsa_{}_{}", all(32), hex(8)), "Grafana token"),
        (format!("sntryu_{}", hex(64)), "Sentry token"),
        (format!("hvs.{}", all(95)), "Vault token"),
        (format!("dp.pt.{}", all(43)), "Doppler token"),
        (format!("ops_eyJ{}", all(260)), "1Password token"),
        (
            format!(
                "AGE-SECRET-KEY-1{}",
                random(58, "QPZRY9X8GF2TVDW0S3JN54KHCE6MUA7L")
            ),
            "age secret key",
        ),
        (format!("ANTHROPIC_API_KEY={}", all(27)), "AI API key"),
        (
            format!("export MISTRAL_API_KEY='{}'", all(32)),
            "AI API key",
        ),
        (
            "postgres://app:Xk9#mP2qLw@db.miweb.com/prod".into(),
            "database password",
        ),
        (
            "https://ana:gT7x9Qm2Lp@git.acme.dev/repo.git".into(),
            "password in an address",
        ),
    ]
}

#[test]
fn finds_the_keys_of_each_provider() {
    let cases = keys();
    for (key, provider) in &cases {
        let text = format!("My key is here: {key} and «{key}».");
        let found = find(&text);
        assert_eq!(
            found.iter().map(|s| s.provider).collect::<Vec<_>>(),
            [*provider; 2],
            "{key}"
        );
        assert_eq!(found[0].id, found[1].id);
        assert!(
            found
                .iter()
                .all(|s| s.covered.chars().count() < 12 && s.id.len() == 16)
        );
        assert!(!covered_text(&text).contains(key.as_str()));
    }
    // No rule is left without a test.
    for rule in RULES.iter() {
        assert!(
            cases.iter().any(|(_, p)| *p == rule.provider),
            "{}",
            rule.provider
        );
    }
}

#[test]
fn the_identifier_is_the_hash_of_the_exact_key() {
    let key = format!("ghp_{}", all(36));
    let hash: String = Sha256::digest(key.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(find(&key)[0].id, hash[..16]);
    // The same key written in another way is still the same key.
    let secret = all(40);
    let a = find(&format!("aws_secret_access_key={secret}"));
    let b = find(&format!("AWS_SECRET_ACCESS_KEY: '{secret}'"));
    assert_eq!(a[0].id, b[0].id);
    assert_eq!(
        find(&format!("My key: glpat-{}.", all(20)))[0].id,
        find(&format!("glpat-{}", all(20)))[0].id
    );
    let text = format!("é {key}");
    assert_eq!(find(&text)[0].at, 3);
}

#[test]
fn examples_are_not_keys() {
    for text in [
        "sk-ant-xxxxxxxxxxxxxxxxxxxxxxxxx",
        "Put your key: sk-ant-TU_CLAVE_AQUI_1234567890abc",
        "ANTHROPIC_API_KEY=REEMPLAZAR_CON_TU_CLAVE",
        "ANTHROPIC_API_KEY=your-api-key",
        "ANTHROPIC_API_KEY=$MY_OTHER_VARIABLE",
        "ANTHROPIC_API_KEY = os.environ[\"ANTHROPIC_API_KEY\"]",
        "OPENAI_API_KEY: process.env.OPENAI_API_KEY",
        "postgres://usuario:contraseña@localhost:5432/mi_base",
        "postgres://user:password@localhost/db",
        "https://user:password@example.com",
        "https://usuario:tu_token@github.com/a/b.git",
        &format!("ghp_{}", "a".repeat(36)),
        "AKIAIOSFODNN7EXAMPLE",
        "gho_16C7e42F292c6912E7710c838347Ae178B4a",
        &format!(
            "https://hooks.slack.com/services/T00000000/B00000000/{}",
            "X".repeat(24)
        ),
        "sk-folding-cube-animation-container-large",
        "the task-management-and-calendar-integration-for-teams",
        "Look for texts like -----BEGIN PRIVATE KEY----- in the code.",
        "-----BEGIN RSA PRIVATE KEY-----\n(your key)\n-----END RSA PRIVATE KEY-----",
        "-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0BAQEFAASC...\n-----END PRIVATE KEY-----",
        "-----BEGIN PUBLIC KEY-----\nMFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE\n-----END PUBLIC KEY-----",
    ] {
        assert_eq!(providers(text), [""; 0], "{text}");
    }
}

#[test]
fn private_keys_are_whole_blocks() {
    let body = all(300)
        .as_bytes()
        .chunks(64)
        .map(|l| String::from_utf8_lossy(l).into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    let block = format!(
        "-----BEGIN RSA PRIVATE KEY-----\nProc-Type: 4,ENCRYPTED\n\n{body}\n-----END RSA PRIVATE KEY-----"
    );
    let text = format!("Before\n{block}\nafter");
    let found = find(&text);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].provider, found[0].at), ("private key", 7));
    assert_eq!(covered_text(&text), "Before\n-----BEG…\nafter");
    // Without its end, in one line as in JSON, and two together.
    assert_eq!(
        providers("-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXktdjE="),
        ["private key"]
    );
    assert_eq!(providers(&block.replace('\n', "\\n")), ["private key"]);
    assert_eq!(providers(&format!("{block}\n{block}")), ["private key"; 2]);
    assert_eq!(
        providers(&format!("-----BEGIN PGP PRIVATE KEY BLOCK-----\n\n{body}")),
        ["private key"]
    );
}

#[test]
fn a_key_is_counted_once_and_in_the_order_of_the_text() {
    let a = format!("ANTHROPIC_API_KEY=sk-ant-api03-{}", all(60));
    assert_eq!(providers(&a), ["Anthropic API key"]);
    let text = format!("hf_{} and sk-ant-api03-{}", all(34), all(60));
    assert_eq!(
        providers(&text),
        ["Hugging Face token", "Anthropic API key"]
    );
    assert_eq!(find("no keys here, 日本語 …"), []);
}

/// Up to where its rule has to read to know what it is.
fn end_of_start(key: &str, provider: &str) -> Option<usize> {
    let mut rules = RULES
        .iter()
        .filter(|r| r.provider == provider && !r.start.is_empty() && r.re.is_match(key));
    rules
        .find_map(|r| pattern(&r.start).find(key))
        .map(|m| m.end())
}

/// As an e-mail, a terminal or a PDF cut it, wherever they do, once its start can be recognised.
#[test]
fn a_key_cut_in_two_lines_is_found_wherever_it_is_cut() {
    for (key, provider) in keys() {
        let Some(start) = end_of_start(&key, provider) else {
            continue;
        };
        let passes: Vec<usize> = (start..key.len())
            .filter(|at| {
                let (a, b) = key.split_at(*at);
                find(&format!("My key is {a}\n{b} and that is all")).is_empty()
                    || (*at > start && find(&format!("> {a}  \r\n> {b}\r\n")).is_empty())
            })
            .collect();
        assert_eq!(passes, [0; 0], "{provider}: {key}");
    }
    // Only letters, and only digits of 0 to f.
    for key in [
        concat!("hf", "_kQzWpLrTnVbXcMfGhJdSyRtUwEoPaBcQeK"),
        "sk-3f9a2c71b0de4586a7c1e2d3b4f50697",
    ] {
        for at in 3..key.len() {
            let (a, b) = key.split_at(at);
            assert_eq!(find(&format!("{a}\n{b}")).len(), 1, "{a} {b}");
        }
    }
}

#[test]
fn a_key_cut_in_lines_is_the_same_key_and_is_covered_whole() {
    let mut cut = 0;
    for (key, provider) in keys() {
        let Some(start) = end_of_start(&key, provider) else {
            continue;
        };
        for width in [30, 40, 60, 72, 76, 80] {
            let lines: Vec<&str> = key
                .as_bytes()
                .chunks(width)
                .filter_map(|l| std::str::from_utf8(l).ok())
                .collect();
            // With so little of it, or when a line is enough to find it, there is nothing to join.
            if width < start || lines.len() == 1 || !find(lines[0]).is_empty() {
                continue;
            }
            let text = format!("Before\n{}\nafter it", lines.join("\n"));
            let found = find(&text);
            assert_eq!(found.len(), 1, "{provider} {width}: {text}");
            assert_eq!(found[0].id, find(&key)[0].id, "{provider} {width}: {text}");
            let covered = covered_text(&text);
            assert!(!covered.contains(lines[lines.len() - 1]), "{covered}");
            assert!(covered.ends_with("\nafter it"), "{covered}");
            cut += 1;
        }
    }
    assert!(cut > 60, "{cut}");
}

#[test]
fn honest_lines_that_start_like_a_key_are_not_one() {
    for text in [
        "ASIA\nADMINISTRACIONES publicas",
        "The tokens of GitHub start with ghp_\nAnd2then come thirty six letters.",
        "hf_token\nAdministrator\nConfiguration\nDocumentation\n",
        "sk-folding-cube-animation-container-large\nGradient2Boosting goes later",
        "The file is sk-learn-for-the-beginners-of-the-course\nGradient2Boosting goes later",
        "SK\nBratislava\n1234567890\nabcdefabcdefabcdef",
        "key-\nvalue\npairs\nof\nthe\nconfiguration\nof2025\n",
        "ghp_xxxxxxxxxxxxxxxxxxxxx\nxxxxxxxxxxxxxxxxxxxxxxxx",
        "npm_config_registry\nnpm_config_cache\nnpm_package_version2",
        "- pat\n- Vk3xP9qLm2Zt",
    ] {
        assert_eq!(providers(text), [""; 0], "{text}");
    }
}
