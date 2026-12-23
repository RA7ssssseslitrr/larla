//! The web server: `POST /order` as `crates/app-ui/src/transport/bridge.rs` gives it, and what a test needs around it.

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use app_service::Service;
use app_shared::{ApiError, ApiResult, ErrorCode, ORDERS, dispatch};
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::net::TcpListener;

use crate::github::{NewRepository, Prepared, Site};
use crate::stage::{Answer, Stage};

pub struct Bridge {
    pub service: Arc<Service>,
    pub stage: Arc<Stage>,
    pub site: Option<Site>,
    pub page: Option<PathBuf>,
}

type Shared = State<Arc<Bridge>>;

/// The one of the program (`crates/app-desktop/tauri.conf.json`), with `connect-src` for this server.
const POLICY: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; \
    font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
/// A background picture or a library of texts fits; the service has its own limits.
const MOST: usize = 64 * 1024 * 1024;

struct Failure(ApiError);

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        (StatusCode::UNPROCESSABLE_ENTITY, Json(self.0)).into_response()
    }
}

impl From<ApiError> for Failure {
    fn from(e: ApiError) -> Self {
        Failure(e)
    }
}

pub fn router(bridge: Bridge, port: u16) -> Router {
    Router::new()
        .route("/order", post(order))
        .route("/dialogs", post(dialogs))
        .route("/seen", get(seen).delete(forget))
        .route("/github", get(asked))
        .route("/github/answers", post(prepare))
        .route("/github/repository", post(repository))
        .fallback(get(page))
        .layer(DefaultBodyLimit::max(MOST))
        .layer(middleware::from_fn(move |request, next| {
            guard(port, request, next)
        }))
        .with_state(Arc::new(bridge))
}

/// # Errors
/// If this computer does not let the program listen there.
pub async fn serve(listener: TcpListener, bridge: Bridge) -> std::io::Result<()> {
    let port = listener.local_addr()?.port();
    axum::serve(listener, router(bridge, port)).await
}

/// A page of the internet that is open in the same browser can also call `127.0.0.1`. The name with which it calls and
/// the place it comes from give it away.
async fn guard(port: u16, request: Request, next: Next) -> Response {
    let headers = request.headers();
    let host = headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or_default();
    if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") {
        return (StatusCode::MISDIRECTED_REQUEST, "wrong host").into_response();
    }
    let origin = headers.get(header::ORIGIN).cloned();
    if origin.as_ref().is_some_and(|o| !is_local(o)) {
        return (StatusCode::FORBIDDEN, "wrong origin").into_response();
    }
    let asking = request.method() == Method::OPTIONS;
    let mut response = if asking {
        StatusCode::NO_CONTENT.into_response()
    } else {
        next.run(request).await
    };
    // `trunk serve` has the page in another port.
    if let Some(origin) = origin {
        let headers = response.headers_mut();
        headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_METHODS,
            HeaderValue::from_static("GET, POST, DELETE"),
        );
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_HEADERS,
            HeaderValue::from_static("content-type"),
        );
        headers.insert(header::VARY, HeaderValue::from_static("origin"));
    }
    response
}

fn is_local(origin: &HeaderValue) -> bool {
    let Some(rest) = origin.to_str().ok().and_then(|o| o.strip_prefix("http://")) else {
        return false;
    };
    let (host, port) = rest.split_once(':').unwrap_or((rest, "80"));
    (host == "127.0.0.1" || host == "localhost") && port.parse::<u16>().is_ok()
}

#[derive(Deserialize)]
struct Order {
    name: String,
    #[serde(default)]
    data: Value,
}

async fn order(
    State(bridge): Shared,
    Query(from): Query<Window>,
    Json(order): Json<Order>,
) -> Result<Json<Value>, Failure> {
    let quick = ORDERS
        .iter()
        .any(|(name, quick)| *name == order.name && *quick);
    if from.window.as_deref() == Some("quick") && !quick {
        return Err(ApiError::new(ErrorCode::BadRequest)
            .detail("the quick window cannot give this order")
            .into());
    }
    let work =
        tokio::task::spawn_blocking(move || dispatch(&*bridge.service, &order.name, order.data));
    let answer: ApiResult<Value> = work
        .await
        .unwrap_or_else(|e| Err(ApiError::new(ErrorCode::Internal).detail(e.to_string())));
    Ok(Json(answer?))
}

#[derive(Deserialize)]
struct Window {
    window: Option<String>,
}

async fn dialogs(State(bridge): Shared, Json(answers): Json<Vec<Answer>>) -> StatusCode {
    bridge.stage.prepare(answers);
    StatusCode::NO_CONTENT
}

async fn seen(State(bridge): Shared) -> impl IntoResponse {
    Json(bridge.stage.seen())
}

async fn forget(State(bridge): Shared) -> StatusCode {
    bridge.stage.forget();
    StatusCode::NO_CONTENT
}

fn site(bridge: &Bridge) -> Result<&Site, Failure> {
    let missing = || ApiError::new(ErrorCode::Unsupported).detail("start it with --github");
    bridge.site.as_ref().ok_or_else(|| Failure(missing()))
}

async fn asked(State(bridge): Shared) -> Result<impl IntoResponse, Failure> {
    Ok(Json(json!(site(&bridge)?.asked())))
}

async fn prepare(
    State(bridge): Shared,
    Json(prepared): Json<Prepared>,
) -> Result<StatusCode, Failure> {
    site(&bridge)?.prepare(prepared);
    Ok(StatusCode::NO_CONTENT)
}

async fn repository(
    State(bridge): Shared,
    Json(new): Json<NewRepository>,
) -> Result<StatusCode, Failure> {
    site(&bridge)?.repository(&new)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn page(State(bridge): Shared, uri: Uri) -> Response {
    let Some(root) = &bridge.page else {
        return (StatusCode::NOT_FOUND, "start it with --page").into_response();
    };
    let Some(file) = inside(root, uri.path()) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match tokio::task::spawn_blocking(move || {
        std::fs::read(&file).map(|bytes| (bytes, kind_of(&file)))
    })
    .await
    {
        Ok(Ok((bytes, kind))) => {
            let mut headers = HeaderMap::new();
            headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(kind));
            headers.insert(
                header::CONTENT_SECURITY_POLICY,
                HeaderValue::from_static(POLICY),
            );
            headers.insert(
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            );
            headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            (headers, Body::from(bytes)).into_response()
        }
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

/// The file of an address, never outside the folder. The interface has no names with odd letters, so nothing is decoded.
fn inside(root: &Path, address: &str) -> Option<PathBuf> {
    let name = address.trim_start_matches('/');
    let name = Path::new(if name.is_empty() { "index.html" } else { name });
    name.components()
        .all(|c| matches!(c, Component::Normal(_)))
        .then(|| root.join(name))
}

fn kind_of(file: &Path) -> &'static str {
    match file.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_pages_of_this_computer_are_local() {
        for good in [
            "http://127.0.0.1",
            "http://127.0.0.1:8080",
            "http://localhost:1",
        ] {
            assert!(is_local(&HeaderValue::from_static(good)), "{good}");
        }
        for bad in [
            "null",
            "https://127.0.0.1:1",
            "http://127.0.0.1.example.com",
            "http://localhost.example.com:80",
            "http://example.com",
            "http://127.0.0.1:80@example.com",
            "http://localhost:80/x",
            "file://",
            "",
        ] {
            assert!(!is_local(&HeaderValue::from_static(bad)), "{bad}");
        }
    }

    #[test]
    fn no_address_gets_out_of_the_folder() {
        let root = Path::new("/page");
        assert_eq!(inside(root, "/"), Some("/page/index.html".into()));
        assert_eq!(
            inside(root, "/styles/a.css"),
            Some("/page/styles/a.css".into())
        );
        for bad in ["/../secret", "/a/../../secret", "//../x", "/./x/.."] {
            assert_eq!(inside(root, bad), None, "{bad}");
        }
        assert_eq!(
            inside(root, "//etc/passwd"),
            Some("/page/etc/passwd".into())
        );
    }
}
