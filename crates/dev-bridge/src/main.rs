#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![cfg_attr(not(test), deny(clippy::panic, clippy::unreachable))]

use std::path::PathBuf;
use std::sync::Arc;

use app_service::{Keychain, MemoryKeychain, Service, Sites, System};
use clap::Parser;
use dev_bridge::github::Site;
use dev_bridge::server::{self, Bridge};
use dev_bridge::stage::Stage;

/// The real program behind a web server that only this computer can reach. See crates/dev-bridge/README.md.
#[derive(Parser)]
struct Options {
    /// Where the libraries live. Without it, a temporary folder that disappears at the end.
    #[arg(long)]
    data: Option<PathBuf>,
    /// 0 takes a free one.
    #[arg(long, default_value_t = 8790)]
    port: u16,
    /// Also serves the interface, usually crates/app-ui/dist.
    #[arg(long)]
    page: Option<PathBuf>,
    /// The language of the system.
    #[arg(long, default_value = "en-US")]
    language: String,
    /// A computer without a place for passwords.
    #[arg(long)]
    no_keychain: bool,
    /// The number of a newer version of the program, that it can bring by itself.
    #[arg(long)]
    update: Option<String>,
    /// A pretend GitHub on this computer.
    #[arg(long)]
    github: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = Options::parse();
    let temporary = if options.data.is_none() {
        Some(tempfile::tempdir()?)
    } else {
        None
    };
    let data = match (&options.data, &temporary) {
        (Some(data), _) => std::path::absolute(data)?,
        (None, Some(dir)) => dir.path().to_owned(),
        (None, None) => return Err("no data folder".into()),
    };

    let stage = Arc::new(Stage::new(data.clone(), options.language, options.update)?);
    let keychain = if options.no_keychain {
        MemoryKeychain::broken()
    } else {
        MemoryKeychain::default()
    };
    let site = if options.github {
        Some(Site::open(data.join("github"))?)
    } else {
        None
    };
    let sites = site.as_ref().map_or_else(Sites::real, Site::sites);
    let system: Arc<dyn System> = stage.clone();
    let keychain: Arc<dyn Keychain> = Arc::new(keychain);
    let service = Arc::new(Service::open(&data.join("data"), system, keychain, sites)?);

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", options.port)).await?;
    // Whoever starts it from a script reads this line.
    println!("http://127.0.0.1:{}", listener.local_addr()?.port());
    let bridge = Bridge {
        service: service.clone(),
        stage,
        site,
        page: options.page,
    };
    tokio::select! {
        ended = server::serve(listener, bridge) => ended?,
        _ = tokio::signal::ctrl_c() => {}
    }
    service.stop();
    Ok(())
}
