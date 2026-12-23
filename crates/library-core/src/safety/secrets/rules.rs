//! The shape of the keys of each provider.

use std::sync::LazyLock;

use regex::Regex;

use super::super::pattern;
use super::examples::{
    is_made_up, is_mixed, is_place, is_service_role, is_weak, looks_like_example,
    looks_like_example_from, password_in,
};

pub(super) struct Rule {
    pub provider: &'static str,
    /// How it begins, to know it when its line ends too soon. Empty when it has no shape of its own.
    pub start: String,
    /// When there is a group, the group is the key.
    pub re: Regex,
    pub is_example: fn(&str) -> bool,
}

/// What goes before the secret key of AWS, also as its page and its programs show it: in a table, or after `[None]:`.
const AWS_SECRET: &str = r#"(?i:secret[ _-]?access[ _-]?key["'`*]*(?:[ \t]*\[[^\]\n]{0,40}\])?(?:\s*[:=|,>]\s*["'`]?|\s+))"#;
const AZURE: &str = r#"(?i:(?:account|sharedaccess)key(?:["']?\s*[:=]\s*["']?|>))"#;
const DISCORD: &str =
    r"(?i:https://(?:ptb\.|canary\.)?discord(?:app)?\.com/api(?:/v[0-9]{1,2})?/webhooks/)";

/// The order matters: when two rules find the same thing, the first one counts.
pub(super) static RULES: LazyLock<Vec<Rule>> = LazyLock::new(|| {
    let with = |provider, start: &str, re: &str, is_example| Rule {
        provider,
        start: start.to_owned(),
        re: pattern(re),
        is_example,
    };
    // A key starts where a word starts, also after a low line: `my_ghp_…`. That low line is not part of it.
    let word = |start: &str| format!(r"(?-u:\b|_)(?:{start})");
    let shape = |provider, start: &str, rest: &str| {
        let start = word(start);
        with(
            provider,
            &start,
            &format!("{start}{rest}"),
            looks_like_example,
        )
    };
    // Its letters can be words joined with hyphens: `xai-explained-to-a-class-of-teachers` is the name of a file.
    let loose = |provider, start: &str, rest: &str| {
        let start = word(start);
        with(provider, &start, &format!("{start}{rest}"), |v| {
            looks_like_example(v) || !is_made_up(v)
        })
    };
    vec![
        loose(
            "Anthropic access token",
            "sk-ant-o(?:at|rt)[0-9]{2}-",
            "[A-Za-z0-9_-]{20,}",
        ),
        loose("Anthropic API key", "sk-ant-", "[A-Za-z0-9_-]{20,}"),
        shape("OpenRouter API key", "sk-or-v1-", "[a-fA-F0-9]{40,}"),
        // Other companies use the same start (`sk-` and 32 letters or more).
        loose(
            "OpenAI API key",
            "sk-(?:proj-|svcacct-|admin-)?",
            "[A-Za-z0-9_-]{32,}",
        ),
        loose("GitHub token", "gh[pour]_", "[A-Za-z0-9]{36,}"),
        loose("GitHub token", "ghs_", "[A-Za-z0-9._-]{36,}"),
        loose("GitHub token", "github_pat_", "[A-Za-z0-9_]{50,}"),
        loose(
            "GitLab token",
            "gl(?:pat|dt|rt|cbt|ptt|ft|soat|agent|imt|oas)-",
            "[A-Za-z0-9_.-]{20,}",
        ),
        shape(
            "AWS access key",
            "A3T[A-Z0-9]|AKIA|ASIA|ABIA|ACCA",
            r"[0-9A-Z]{16}(?-u:\b)",
        ),
        with(
            "AWS secret key",
            AWS_SECRET,
            &format!("{AWS_SECRET}([A-Za-z0-9/+]{{40}})"),
            |v| looks_like_example(v) || !is_mixed(v),
        ),
        // The keys of a storage account or of a queue: whoever has one is the owner.
        with(
            "Azure account key",
            AZURE,
            &format!("{AZURE}([A-Za-z0-9+/]{{42,}}={{0,2}})"),
            // The one of the emulator is the same for everybody.
            |v| looks_like_example(v) || v.starts_with("Eby8vdM02xNOcqFlqUwJPLlmEtlCDXJ1"),
        ),
        with(
            "Google API key",
            &word("AIza"),
            r"(?-u:\b|_)(AIza[0-9A-Za-z_-]{35})(?:[^0-9A-Za-z_-]|$)",
            looks_like_example,
        ),
        loose("Google Gemini API key", r"AQ\.", "[A-Za-z0-9_-]{40,}"),
        loose("Google access token", r"ya29\.", "[0-9A-Za-z_-]{30,}"),
        loose("Google access token", "1//0", "[0-9A-Za-z_-]{40,}"),
        loose("Google client secret", "GOCSPX-", "[0-9A-Za-z_-]{28}"),
        loose("Slack token", "xox[abeposr]-", "[0-9A-Za-z-]{10,}"),
        loose(
            "Slack token",
            "xapp-[0-9]-",
            "[A-Za-z0-9]+-[0-9]+-[A-Za-z0-9]+",
        ),
        with(
            "Slack webhook",
            r"https://hooks\.slack\.com/(?:services|workflows|triggers)/",
            r"https://hooks\.slack\.com/(?:services/T[A-Z0-9]+/B[A-Z0-9]+/[A-Za-z0-9]{20,}|(?:workflows|triggers)/[A-Za-z0-9+/]{40,})",
            looks_like_example,
        ),
        with(
            "Discord webhook",
            DISCORD,
            &format!("{DISCORD}[0-9]+/[A-Za-z0-9_-]{{50,}}"),
            looks_like_example,
        ),
        shape(
            "Discord bot token",
            r"[MNO][A-Za-z0-9_-]{23,27}\.[A-Za-z0-9_-]{6}\.",
            "[A-Za-z0-9_-]{27,}",
        ),
        with(
            "Telegram bot token",
            &word("(?:bot)?[0-9]{8,10}:AA"),
            // Its address has the token right after `bot`.
            r"(?-u:\b|_)(?:bot)?([0-9]{8,10}:AA[0-9A-Za-z_-]{33})(?-u:\b)",
            looks_like_example,
        ),
        shape(
            "Stripe key",
            "(?:sk|rk)_(?:live|test|prod)_",
            "[0-9A-Za-z]{20,}",
        ),
        shape("Stripe key", "whsec_", "[0-9A-Za-z+/]{32,}"),
        shape("Hugging Face token", "hf_", r"[A-Za-z0-9]{30,}(?-u:\b)"),
        shape("npm token", "npm_", r"[A-Za-z0-9]{36}(?-u:\b)"),
        shape("PyPI token", "pypi-", "AgEIcHlwaS5vcmc[A-Za-z0-9_-]{50,}"),
        shape(
            "SendGrid API key",
            r"SG\.",
            r"[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{43}(?-u:\b)",
        ),
        shape("Twilio API key", "SK", r"[0-9a-fA-F]{32}(?-u:\b)"),
        shape("Mailgun API key", "key-", r"[0-9a-f]{32}(?-u:\b)"),
        shape(
            "Brevo API key",
            "xkeysib-",
            "[a-fA-F0-9]{64}-[A-Za-z0-9]{16}",
        ),
        shape(
            "Resend API key",
            "re_",
            r"[A-Za-z0-9]{8}_[A-Za-z0-9]{24}(?-u:\b)",
        ),
        shape("Groq API key", "gsk_", "[A-Za-z0-9]{40,}"),
        loose("Fireworks API key", "fw_", r"[A-Za-z0-9]{22,}(?-u:\b)"),
        shape(
            "DeepL API key",
            "[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}",
            r"[0-9a-f]{12}:fx(?-u:\b)",
        ),
        loose("xAI API key", "xai-", "[A-Za-z0-9_-]{40,}"),
        shape("Replicate API key", "r8_", "[A-Za-z0-9]{30,}"),
        shape("Perplexity API key", "pplx-", "[A-Za-z0-9]{40,}"),
        shape("Cerebras API key", "csk-", "[a-z0-9]{40,}"),
        shape(
            "Tavily API key",
            "tvly-(?:[A-Za-z0-9]{6}-)?",
            "[A-Za-z0-9]{32,}",
        ),
        shape(
            "Pinecone API key",
            "pcsk_",
            "[A-Za-z0-9]{5,6}_[A-Za-z0-9]{50,}",
        ),
        shape(
            "LangSmith API key",
            "lsv2_(?:pt|sk)_",
            "[0-9a-fA-F]{32}_[0-9a-fA-F]{10}",
        ),
        shape("Notion API key", "secret_|ntn_", "[A-Za-z0-9]{40,}"),
        shape("Airtable token", "pat", r"[A-Za-z0-9]{14}\.[a-f0-9]{64}"),
        shape("Linear API key", "lin_api_", "[A-Za-z0-9]{40}"),
        loose("Figma token", "figd_", "[A-Za-z0-9_-]{38,}"),
        loose("Atlassian token", "ATAT", "[A-Za-z0-9_=-]{100,}"),
        shape(
            "Postman API key",
            "PMAK-",
            "[a-fA-F0-9]{24}-[a-fA-F0-9]{34}",
        ),
        shape(
            "Shopify token",
            "shp(?:at|ca|pa|ss)_",
            r"[a-fA-F0-9]{32}(?-u:\b)",
        ),
        loose("Supabase key", "sbp_", "[a-z0-9_-]{40}"),
        loose("Supabase key", "sb_secret_", "[A-Za-z0-9_-]{28,}"),
        // The other tokens of this shape are personal data: this one opens the whole database, and never expires.
        with(
            "Supabase service_role key",
            &word("eyJ"),
            r"(?-u:\b|_)(eyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,})",
            |v| !is_service_role(v),
        ),
        loose("Vercel token", "vc[pk]_", "[A-Za-z0-9_-]{50,}"),
        shape("Cloudflare token", "cf[ua]t_", "[A-Za-z0-9]{48}"),
        shape("DigitalOcean token", "do[opr]_v1_", r"[a-f0-9]{64}(?-u:\b)"),
        shape("Databricks token", "dapi", "[a-f0-9]{32}"),
        shape("Grafana token", "glsa_", "[A-Za-z0-9]{32}_[A-Fa-f0-9]{8}"),
        shape("Grafana token", "glc_", "[A-Za-z0-9+/]{40,}"),
        shape("Sentry token", "sntryu_", "[a-f0-9]{64}"),
        shape("Sentry token", "sntrys_", "[A-Za-z0-9+/=_]{60,}"),
        loose("Vault token", r"hvs\.", "[A-Za-z0-9_-]{90,}"),
        shape("Doppler token", r"dp\.pt\.", "[A-Za-z0-9]{43}"),
        shape("1Password token", "ops_eyJ", "[A-Za-z0-9+/]{100,}"),
        shape(
            "age secret key",
            "(?i:AGE-SECRET-KEY-(?:PQ-)?1)",
            "(?i:[QPZRY9X8GF2TVDW0S3JN54KHCE6MUA7L]{58,})",
        ),
        // `settings.OPENAI_API_KEY`, `os.environ["…"]` and `op://…` say where the key is. In Japanese nothing separates the
        // key from the word that goes after it.
        with(
            "AI API key",
            "",
            r#"(?i)(?:ANTHROPIC|OPENAI|GEMINI|GOOGLE|MISTRAL|COHERE|DEEPSEEK|GROQ|XAI|OPENROUTER)_API_KEY["']?\s*[:=]\s*["']?([!#%&(-+\--:<-~]{8,})"#,
            |v| looks_like_example(v) || v.contains(['(', '[']) || is_place(v) || !is_made_up(v),
        ),
        with(
            "database password",
            "",
            r#"(?i)(?-u:\b|_)(?:postgres(?:ql)?|mysql|mariadb|mongodb(?:\+srv)?|rediss?|amqps?|mssql)://[^\s:/@"'<>]*:[^\s@/"'<>]{6,}@[^\s/\\"'<>]+"#,
            |v| password_in(v).is_none_or(|p| is_weak(p) || looks_like_example_from(p, 2.5)),
        ),
        // `Server=…;User Id=…;Password=…`
        with(
            "database password",
            "",
            r#"(?i)(?-u:\b)(?:user(?: ?id|name)?|uid)\s*=[^;\n"']{1,100};\s*(?:password|pwd)\s*=\s*([^\s;"'<>{}]{6,})"#,
            |p| {
                p.starts_with(['$', '%', '#', '*']) || is_weak(p) || looks_like_example_from(p, 2.5)
            },
        ),
        // The signs that separate an address from the e-mail that goes after it are not part of a password:
        // `"https://acme.com","email":"Ana.Garcia@acme.com"`.
        with(
            "password in an address",
            "",
            r##"(?i)(?-u:\b|_)(?:https?|ftps?|sftp|ssh)://[^\s:/@"'`<>()\[\]{},;|?#&=]*:[^\s@/"'`<>()\[\]{},]{6,}@[^\s/\\"'<>]+"##,
            |v| {
                password_in(v).is_none_or(|p| {
                    let digit = p.bytes().any(|b| b.is_ascii_digit());
                    let both_cases = p.bytes().any(|b| b.is_ascii_uppercase())
                        && p.bytes().any(|b| b.is_ascii_lowercase());
                    is_weak(p) || !(digit || both_cases) || looks_like_example_from(p, 2.5)
                })
            },
        ),
    ]
});
