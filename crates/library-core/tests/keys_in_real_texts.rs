//! Keys as people really paste them (in a table, in an address, cut by an e-mail). The keys are invented.

use library_core::safety::secrets::{covered_text, find};

const ALL: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

/// Letters that look random and are always the same.
fn random(n: usize, letters: &str) -> String {
    let letters: Vec<char> = letters.chars().collect();
    let mut x: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        letters[(x % letters.len() as u64) as usize]
    };
    (0..n).map(|_| next()).collect()
}

fn id(text: &str) -> String {
    let found = find(text);
    assert_eq!(found.len(), 1, "{text}: {found:?}");
    found[0].id.clone()
}

#[test]
fn a_private_key_in_a_table_or_a_page_is_found() {
    let key = format!(
        "-----BEGIN PRIVATE KEY-----\n{}\n{}\n-----END PRIVATE KEY-----",
        "MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC7VJTUt9Us8cKj",
        "MzEfYyjiWA4R4/M2bS1GB4t7NXp98C3SC6dVMvDuictGeurT8jNbvJZHtCSuYEvu"
    );
    for end in [
        "<br>",
        "<BR />",
        "<br/>\n",
        "</div>\n<div>",
        "</p><p class=\"key\">",
        "&lt;br&gt;",
        "<wbr>",
    ] {
        let text = format!("| The server | {} |", key.replace('\n', end));
        assert_eq!(id(&text), id(&key), "{text}");
        assert_eq!(covered_text(&text), "| The server | -----BEG… |");
    }
    for example in ["<your key>", "<tu clave>", "<body>", "<b64 of the key>"] {
        let text = format!(
            "-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0B{example}\n-----END PRIVATE KEY-----"
        );
        assert_eq!(find(&text), [], "{text}");
    }
}

#[test]
fn the_key_of_a_telegram_bot_is_found_in_its_address() {
    let key = format!("7302918465:AA{}", random(33, ALL));
    for text in [
        format!("https://api.telegram.org/bot{key}/sendMessage"),
        format!("curl -F chat_id=1 https://api.telegram.org/file/bot{key}/a.jpg"),
        format!("https%3A%2F%2Fapi.telegram.org%2Fbot{key}%2FgetMe"),
    ] {
        assert_eq!(id(&text), id(&key), "{text}");
        assert!(!covered_text(&text).contains(&key[14..]), "{text}");
    }
}

#[test]
fn the_secret_key_of_amazon_is_found_as_its_page_and_its_programs_show_it() {
    let key = "k3Jx9QpL2vRt7ZwNb8YcH4mSk3Jx9QpL2vRt7Zw1";
    for text in [
        format!("AWS Secret Access Key: {key}"),
        format!("AWS Secret Access Key [None]: {key}"),
        format!("aws_secret_access_key\t{key}"),
        format!("| Secret access key | {key} |"),
        format!("**Secret access key**\n{key}"),
        format!("secret-access-key,{key}"),
    ] {
        assert_eq!(
            id(&text),
            id(&format!("aws_secret_access_key={key}")),
            "{text}"
        );
    }
    for honest in [
        "Your secret access key: internationalizationandlocalizationofthem",
        "The secret access key /documentation/of/the/service/for/beginners/ says how",
        "Secret access key\nAccess key ID\nRegion",
    ] {
        assert_eq!(find(honest), [], "{honest}");
    }
}

#[test]
fn a_key_is_found_however_a_page_an_address_or_a_program_writes_it() {
    let key = format!("ghp_{}", random(36, ALL));
    let (start, end) = key.split_at(20);
    for (written, what) in [
        (key.replace('_', "&#95"), "an entity without its end"),
        (key.replace('_', "\\u{5f}"), "an escape with braces"),
        (
            format!("{start}%E2%80%8B{end}"),
            "a hidden letter in an address",
        ),
        (format!("{start}%C2%AD{end}"), "a hyphen that is not seen"),
        (format!("{start}&#8203;{end}"), "a hidden letter in a page"),
    ] {
        let found = find(&format!("Use {written} here"));
        assert_eq!(found.len(), 1, "{what}: {written}");
        assert_eq!(found[0].id, id(&key), "{what}");
    }
    let body = random(400, ALL);
    let form = format!("key=-----BEGIN+PRIVATE+KEY-----%0A{body}%0A-----END+PRIVATE+KEY-----");
    assert_eq!(find(&form)[0].provider, "private key");
}

#[test]
fn a_real_key_beside_a_word_of_an_example_is_a_key() {
    let long = random(60, ALL);
    for text in [
        format!("sk-ant-api03-{long}-example"),
        format!("sk-ant-api03-{long}_here"),
        format!("ghp_{}123456{}", random(6, ALL), random(24, ALL)),
    ] {
        assert_eq!(find(&text).len(), 1, "{text}");
    }
    for text in [
        "sk-ant-api03-your-key-goes-here-and-it-is-long-enough-example",
        "sk-proj-abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ",
        "ghp_16C7e42F292c6912E7710c838347Ae178B4a",
        "sk-ant-api03-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx_here",
    ] {
        assert!(find(text).is_empty(), "{text}");
    }
}

#[test]
fn the_password_of_a_connection_string_is_found() {
    let password = random(14, ALL);
    for text in [
        format!("Server=db.acme.com;Database=shop;User Id=sa;Password={password};"),
        format!("\"Host=10.0.0.4;Username=app;Password={password}\""),
        format!("Uid=root; Pwd={password}; Server=db"),
    ] {
        let found = find(&text);
        assert_eq!(found.len(), 1, "{text}");
        assert_eq!(found[0].provider, "database password");
    }
    for text in [
        "Server=myServerAddress;Database=myDataBase;User Id=myUsername;Password=myPassword;",
        "Server=db;User ID=app;Password={your_password};",
        "Server=db;User ID=app;Password=$(DbPassword);",
        "Server=db;User ID=app;Password=********;",
    ] {
        assert!(find(text).is_empty(), "{text}");
    }
}

/// The letters of a key can be hyphens, and then no piece of it is long: hardly any may pass.
#[test]
fn a_key_with_hyphens_inside_is_a_key() {
    const WITH_HYPHENS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let many = random(28 * 500, WITH_HYPHENS);
    let of = |n: usize| many.as_bytes().chunks(28).map(move |k| &k[..n]);
    for (start, n) in [("glpat-", 20), ("GOCSPX-", 28), ("sb_secret_", 28)] {
        let passed: Vec<String> = of(n)
            .map(|k| format!("{start}{}", String::from_utf8_lossy(k)))
            .filter(|key| find(&format!("The key is {key} and more")).is_empty())
            .collect();
        assert!(passed.len() <= 5, "{} of 500: {passed:?}", passed.len());
    }
}

#[test]
fn what_goes_after_a_key_without_a_space_does_not_hide_it() {
    let key = random(32, ALL);
    for text in [
        format!("OPENAI_API_KEY={key}を設定してください"),
        format!("MISTRAL_API_KEY={key};HOME_PAGE=https://acme.example"),
        format!("{{GROQ_API_KEY:{key},url:https://acme.example}}"),
    ] {
        assert_eq!(id(&text), id(&format!("OPENAI_API_KEY={key}")), "{text}");
    }
}
