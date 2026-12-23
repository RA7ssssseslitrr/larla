//! The server as a browser or a script sees it, by the wire.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::sync::Arc;

use app_service::{Keychain, MemoryKeychain, Service, System};
use dev_bridge::github::Site;
use dev_bridge::server::{self, Bridge};
use dev_bridge::stage::Stage;
use library_core::{ItemKind, Meta};
use library_forge::testing::SECRET;
use serde_json::{Value, json};
use tempfile::TempDir;

struct Server {
    port: u16,
    dir: TempDir,
    // Dropped at the end: the server lives while it does.
    _runtime: tokio::runtime::Runtime,
}

struct Answer {
    status: u16,
    headers: String,
    body: String,
}

impl Answer {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or_else(|e| panic!("{e}: {}", self.body))
    }
}

impl Server {
    fn start(page: bool) -> Server {
        let dir = TempDir::new().unwrap();
        let folder = dir.path().join("page");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(
            folder.join("index.html"),
            "<!doctype html><title>Hello</title>",
        )
        .unwrap();
        std::fs::write(dir.path().join("secret"), "not for you").unwrap();

        let stage = Arc::new(
            Stage::new(dir.path().to_owned(), "es-ES".into(), Some("9.0.0".into())).unwrap(),
        );
        let site = Site::open(dir.path().join("github")).unwrap();
        let system: Arc<dyn System> = stage.clone();
        let keychain: Arc<dyn Keychain> = Arc::new(MemoryKeychain::default());
        let service = Arc::new(
            Service::open(&dir.path().join("data"), system, keychain, site.sites()).unwrap(),
        );
        let bridge = Bridge {
            service,
            stage,
            site: Some(site),
            page: page.then_some(folder),
        };

        let runtime = tokio::runtime::Runtime::new().unwrap();
        let listener = runtime
            .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
            .unwrap();
        let port = listener.local_addr().unwrap().port();
        runtime.spawn(server::serve(listener, bridge));
        Server {
            port,
            dir,
            _runtime: runtime,
        }
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    /// Written by hand, because a library would correct the hostile ones.
    fn raw(&self, line: &str, headers: &[(&str, &str)], body: &str) -> Answer {
        let mut wire = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        let mut request = format!(
            "{line} HTTP/1.1\r\nConnection: close\r\nContent-Length: {}\r\n",
            body.len()
        );
        for (name, value) in headers {
            request += &format!("{name}: {value}\r\n");
        }
        if !headers.iter().any(|(name, _)| *name == "Host") {
            request += &format!("Host: 127.0.0.1:{}\r\n", self.port);
        }
        wire.write_all(format!("{request}\r\n{body}").as_bytes())
            .unwrap();
        let mut answer = String::new();
        wire.read_to_string(&mut answer).unwrap();
        let (headers, body) = answer.split_once("\r\n\r\n").unwrap();
        let status = headers.split(' ').nth(1).unwrap().parse().unwrap();
        Answer {
            status,
            headers: headers.to_lowercase(),
            body: body.into(),
        }
    }

    fn post(&self, path: &str, body: &Value) -> Answer {
        self.raw(
            &format!("POST {path}"),
            &[("Content-Type", "application/json")],
            &body.to_string(),
        )
    }

    fn order(&self, name: &str, data: Value) -> Value {
        let answer = self.post("/order", &json!({ "name": name, "data": data }));
        assert_eq!(answer.status, 200, "{name}: {}", answer.body);
        answer.json()
    }

    fn seen(&self) -> Value {
        self.raw("GET /seen", &[], "").json()
    }
}

fn prompt(library: &str, title: &str) -> Value {
    let meta = Meta::new(ItemKind::Prompt, title);
    json!({ "save": { "library": library, "path": null, "expected": null, "draft": { "lang": "en", "meta": meta, "body": "Say hello to {{name}}." } } })
}

#[test]
fn answers_orders_like_the_program() {
    let server = Server::start(false);
    let info = server.order("app_info", json!({}));
    assert_eq!(
        (&info["name"], &info["system_language"]),
        (&json!(app_shared::APP_NAME), &json!("es"))
    );
    assert_eq!(
        server.order("copy_text", json!({ "text": "hola" })),
        Value::Null
    );
    assert_eq!(server.seen()["copied"], json!(["hola"]));
    assert_eq!(server.order("check_update", json!({}))["version"], "9.0.0");
    server.order("install_update", json!({}));
    assert_eq!(server.seen()["updated"], 1);

    let unknown = server.post("/order", &json!({ "name": "format_disk", "data": {} }));
    assert_eq!(
        (unknown.status, &unknown.json()["code"]),
        (422, &json!("bad_request"))
    );
    let wrong = server.post(
        "/order",
        &json!({ "name": "copy_text", "data": { "text": 7 } }),
    );
    assert_eq!(
        (wrong.status, &wrong.json()["code"]),
        (422, &json!("bad_request"))
    );
    assert_eq!(server.raw("DELETE /seen", &[], "").status, 204);
    assert_eq!(server.seen()["copied"], json!([]));
}

#[test]
fn the_quick_window_has_its_limits_here_too() {
    let server = Server::start(false);
    let ask = |name: &str, data: Value| {
        server.post(
            "/order?window=quick",
            &json!({ "name": name, "data": data }),
        )
    };
    assert_eq!(ask("app_info", json!({})).status, 200);
    let refused = ask("forget_activity", json!({}));
    assert_eq!(
        (refused.status, &refused.json()["code"]),
        (422, &json!("bad_request"))
    );
}

#[test]
fn a_page_of_the_internet_gets_nothing() {
    let server = Server::start(true);
    let own = format!("http://127.0.0.1:{}", server.port);
    for host in [
        "example.com",
        "",
        "127.0.0.1",
        "127.0.0.1:1",
        "localhost.example.com",
        "[::1]:80",
    ] {
        assert_eq!(
            server.raw("GET /seen", &[("Host", host)], "").status,
            421,
            "{host}"
        );
    }
    for origin in [
        "https://example.com",
        "null",
        "http://127.0.0.1.example.com",
        "file://",
    ] {
        for line in ["GET /seen", "OPTIONS /order", "POST /order", "GET /"] {
            let answer = server.raw(line, &[("Origin", origin)], "");
            assert_eq!(answer.status, 403, "{origin} {line}");
            assert!(
                !answer.headers.contains("access-control"),
                "{origin} {line}"
            );
        }
    }
    // What a form of another page can send without asking first.
    let form = server.raw(
        "POST /order",
        &[("Content-Type", "text/plain")],
        r#"{"name":"app_info","data":{}}"#,
    );
    assert_eq!(form.status, 415);

    let answer = server.raw("OPTIONS /order", &[("Origin", &own)], "");
    assert_eq!(answer.status, 204);
    assert!(
        answer
            .headers
            .contains(&format!("access-control-allow-origin: {own}")),
        "{}",
        answer.headers
    );
}

#[test]
fn dialogs_answer_what_was_prepared() {
    let server = Server::start(false);
    let library = "personal";
    let saved = server.order("save_item", prompt(library, "Greeting"));
    let item = &saved["card"]["item"];
    let export = json!({ "item": item, "lang": null, "format": "markdown" });

    assert_eq!(
        server.order("export_item", export.clone()),
        Value::Null,
        "without an answer, the person cancels"
    );
    let folder = server.path().join("out");
    std::fs::create_dir(&folder).unwrap();
    assert_eq!(
        server
            .post(
                "/dialogs",
                &json!([{ "save_in": folder }, { "folder": folder }])
            )
            .status,
        204
    );
    let file = server.order("export_item", export.clone())["path"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        Path::new(&file).starts_with(&folder)
            && std::fs::read_to_string(&file)
                .unwrap()
                .contains("Say hello")
    );

    // The next answer is for another dialog: the test finds out.
    let confused = server.post("/order", &json!({ "name": "export_item", "data": export }));
    assert_eq!(
        (confused.status, &confused.json()["code"]),
        (422, &json!("internal"))
    );
    let dialogs = server.seen()["dialogs"].as_array().unwrap().len();
    assert_eq!(dialogs, 3);
    assert!(server.post("/dialogs", &json!(["explode"])).status >= 400);
}

#[test]
fn the_page_has_the_policy_of_the_program_and_nothing_else_is_served() {
    let server = Server::start(true);
    let page = server.raw("GET /", &[], "");
    assert_eq!((page.status, page.body.contains("Hello")), (200, true));
    assert!(
        page.headers
            .contains("content-security-policy: default-src 'none'"),
        "{}",
        page.headers
    );
    assert_eq!(
        server.raw("GET /index.html?window=quick", &[], "").status,
        200
    );
    for path in [
        "/../secret",
        "/%2e%2e/secret",
        "/..%2fsecret",
        "//etc/passwd",
        "/nothing.js",
    ] {
        let answer = server.raw(&format!("GET {path}"), &[], "");
        assert!(
            answer.status >= 400 && !answer.body.contains("not for you"),
            "{path}: {}",
            answer.status
        );
    }

    // The program is packed with the policy that is tested here, except for how it talks to Rust.
    let packed: Value =
        serde_json::from_str(include_str!("../../app-desktop/tauri.conf.json")).unwrap();
    for (name, value) in packed["app"]["security"]["csp"].as_object().unwrap() {
        let value = value
            .as_str()
            .unwrap()
            .replace(" ipc: http://ipc.localhost", "");
        assert!(
            page.headers
                .contains(&format!("{name} {value}").to_lowercase()),
            "{name} {value}"
        );
    }
    // And the packed one has them all: what `default-src` does not cover would be lost without a word.
    let mut lines = page.headers.lines();
    let served = lines
        .find(|l| l.starts_with("content-security-policy:"))
        .unwrap();
    assert_eq!(
        served.split(';').count(),
        packed["app"]["security"]["csp"].as_object().unwrap().len()
    );
}

#[test]
fn a_library_is_shared_without_internet() {
    let server = Server::start(false);
    let account = server.order("sign_in_with_token", json!({ "token": SECRET }));
    assert_eq!(account["login"], "acme");
    let draft = json!({ "draft": { "name": "Team", "description": "", "color": "" } });
    let library = server.order("create_library", draft)["id"]
        .as_str()
        .unwrap()
        .to_owned();
    server.order("save_item", prompt(&library, "Greeting"));
    let share = json!({ "library": library, "repo_name": "team", "organization": null, "visibility": "private", "allow": [] });
    let shared = server.order("share_library", json!({ "share": share }));
    assert_eq!(shared["remote"]["url"], "https://github.com/acme/team");
    let there = git2::Repository::open(server.path().join("github/acme/team")).unwrap();
    assert!(there.find_reference("refs/heads/main").is_ok());

    let asked = server.raw("GET /github", &[], "").json();
    assert!(
        asked
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["line"] == "POST /api/user/repos"),
        "{asked}"
    );
    let down = json!({ "line": "GET /api/user/repository_invitations?per_page=100", "status": 503, "json": {} });
    assert_eq!(server.post("/github/answers", &down).status, 204);
    let failed = server.post("/order", &json!({ "name": "my_invitations", "data": {} }));
    assert_eq!(failed.status, 422, "{}", failed.body);
    assert!(
        server
            .post("/github/repository", &json!({ "name": "../../out" }))
            .status
            >= 400
    );
}
