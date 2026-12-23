//! The protocol: who asks, which tools they see now and when that changes.

use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, ready};

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, SubscriptionFilter,
};
use rmcp::service::{
    QuitReason, RequestContext, ServerInitializeError, SubscriptionContext, serve_server,
};
use rmcp::{ErrorData, RoleServer, ServerHandler};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::sync::watch;
use tokio::task::spawn_blocking;

use crate::args::Args;
use crate::tools::Order;
use crate::{Refusal, Shelf, words, work};

/// What the open conversation has to know of.
#[derive(Default)]
struct News {
    /// Whether the last list of tools had the ones that write. `None`: it was not asked for, or it is out of date and
    /// the AI knows it.
    listed: Option<bool>,
    /// How many times the list has gone out of date.
    changes: u32,
    /// The client has closed its side.
    over: bool,
}

struct Connector<S> {
    shelf: Arc<S>,
    config: ServerConfig,
    news: Arc<watch::Sender<News>>,
}

/// Attends one conversation until the client closes its side.
pub async fn attend<S, R, W>(shelf: Arc<S>, version: &str, read: R, write: W) -> io::Result<()>
where
    S: Shelf,
    R: AsyncRead + Send + Unpin + 'static,
    W: AsyncWrite + Send + Unpin + 'static,
{
    let news = Arc::new(watch::Sender::new(News::default()));
    let read = UntilOver {
        read,
        news: news.clone(),
    };
    let capabilities = ServerCapabilities::builder()
        .enable_tools()
        .enable_tool_list_changed()
        .build();
    let who = Implementation::new("prompt-library", version).with_title("Library of prompts");
    let connector = Connector {
        shelf,
        config: ServerConfig::new(capabilities)
            .with_server_info(who)
            .with_instructions(words::INSTRUCTIONS),
        news,
    };
    let running = match serve_server(connector, (read, write)).await {
        Ok(running) => running,
        // It opened the door and left without saying anything, as programs do to see whether the connector starts.
        Err(ServerInitializeError::ConnectionClosed(_)) => return Ok(()),
        // The error has the whole message inside, and this ends in the records of the client.
        Err(_) => return Err(io::Error::other("the conversation could not start")),
    };
    match running.waiting().await {
        Ok(QuitReason::JoinError(_)) | Err(_) => {
            Err(io::Error::other("the conversation was cut short"))
        }
        Ok(_) => Ok(()),
    }
}

impl<S: Shelf> Connector<S> {
    /// The libraries are read from the disk, which would stop everything else meanwhile.
    async fn with_shelf<T: Send + 'static>(
        &self,
        ask: impl FnOnce(&S) -> T + Send + 'static,
    ) -> Option<T> {
        let shelf = self.shelf.clone();
        spawn_blocking(move || ask(&shelf)).await.ok()
    }
}

impl<S: Shelf> ServerHandler for Connector<S> {
    fn get_info(&self) -> ServerConfig {
        self.config.clone()
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        // With everything closed it still sees the ones that read, and they tell it how the person opens a library.
        let writes = self.with_shelf(|s| work::cannot_write(s).is_none()).await;
        let writes = writes.unwrap_or(false);
        self.news.send_if_modified(|news| {
            news.listed = Some(writes);
            false
        });
        let shown = Order::ALL.into_iter().filter(|o| writes || !o.writes());
        Ok(ListToolsResult::with_all_items(
            shown.map(Order::tool).collect(),
        ))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let Some(order) = Order::named(&request.name) else {
            return Err(ErrorData::invalid_params("there is no such tool", None));
        };
        let args = Args::new(request.arguments);
        let client = context.client_info();
        let names = client
            .iter()
            .flat_map(|c| [c.title.as_deref().unwrap_or_default(), &c.name]);
        let ai = words::name_of_ai(names);
        let done = self
            .with_shelf(move |shelf| {
                let answer = work::run(shelf, order, args, &ai);
                (answer, work::cannot_write(shelf).is_none())
            })
            .await;
        let Some((answer, writes)) = done else {
            let broken = Refusal::Failed("internal error".into());
            return Ok(refused(words::refusal(&broken, "")));
        };
        let changed = self.news.send_if_modified(|news| {
            let changed = news.listed.is_some_and(|listed| listed != writes);
            if changed {
                news.listed = None;
                news.changes = news.changes.wrapping_add(1);
            }
            changed
        });
        // Clients that started with `initialize` are told directly; the others, through their subscription.
        if changed && context.peer.peer_info().is_some() {
            // If it cannot be told, the connection is ending.
            let _ = context.peer.notify_tool_list_changed().await;
        }
        Ok(match answer {
            Ok(json) => CallToolResult::success(vec![ContentBlock::text(json)]).into(),
            Err(sentence) => refused(sentence),
        })
    }

    fn accepted_subscription_filter(&self, _: &SubscriptionFilter) -> Option<SubscriptionFilter> {
        Some(SubscriptionFilter::builder().tools_list_changed().build())
    }

    async fn listen(&self, context: SubscriptionContext) -> Result<(), ErrorData> {
        let mut news = self.news.subscribe();
        let mut told = news.borrow_and_update().changes;
        loop {
            tokio::select! {
                () = context.cancelled() => return Ok(()),
                alive = news.changed() => if alive.is_err() { return Ok(()) },
            }
            let (changes, over) = {
                let now = news.borrow_and_update();
                (now.changes, now.over)
            };
            if over {
                return Ok(());
            }
            if changes != told {
                told = changes;
                if context.sink().notify_tool_list_changed().await.is_err() {
                    return Ok(());
                }
            }
        }
    }
}

/// The AI reads it and can tell the person, which it cannot do with an error of the protocol.
fn refused(sentence: String) -> CallToolResponse {
    CallToolResult::error(vec![ContentBlock::text(sentence)]).into()
}

/// Notices when the client closes its side. Without this, an open subscription would hold the end for some seconds: the
/// protocol waits for what is not answered yet.
struct UntilOver<R> {
    read: R,
    news: Arc<watch::Sender<News>>,
}

impl<R: AsyncRead + Unpin> AsyncRead for UntilOver<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let before = buf.filled().len();
        let read = ready!(Pin::new(&mut self.read).poll_read(cx, buf));
        if read.is_err() || (buf.filled().len() == before && buf.remaining() > 0) {
            self.news.send_modify(|news| news.over = true);
        }
        Poll::Ready(read)
    }
}
