//! A connector over two small libraries in memory, to try it by hand with any AI program or with the MCP inspector:
//! `npx @modelcontextprotocol/inspector target/debug/examples/stdio`. With `--write`, AIs can write in one of them.

use std::sync::Arc;

mod memory;

fn main() -> std::io::Result<()> {
    let shelf = memory::Memory::new();
    if std::env::args().any(|a| a == "--write") {
        shelf.inside().write_to = Some("mine".into());
    }
    library_mcp::serve_stdio(Arc::new(shelf), env!("CARGO_PKG_VERSION"))
}
