use std::{
    io,
    net::{Ipv4Addr, TcpListener},
    path::PathBuf,
    sync::Arc,
    time::Duration,
};

use axum::{
    Router,
    extract::{Request, State},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use bevy::prelude::*;
use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
        ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
    },
    service::RequestContext,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
    },
};
use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};
use tower_http::limit::RequestBodyLimitLayer;

use crate::bridge;

const PORT: u16 = 7707;
const MAX_BODY_BYTES: usize = 64 * 1024;

struct ToolRequest {
    params: Value,
    reply: oneshot::Sender<Result<Value, String>>,
}

#[derive(Resource)]
pub struct HttpInput {
    requests: mpsc::Receiver<ToolRequest>,
    project: PathBuf,
    endpoint: String,
    announced: bool,
}

#[derive(Clone)]
struct HttpHandler {
    sender: mpsc::Sender<ToolRequest>,
}

impl ServerHandler for HttpHandler {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("vorbe", env!("CARGO_PKG_VERSION")))
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let mut tools: Vec<Tool> = serde_json::from_value(bridge::tools()["tools"].clone())
            .map_err(|error| ErrorData::internal_error(error.to_string(), None))?;
        tools.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(ListToolsResult::with_all_items(tools))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let (reply, wait) = oneshot::channel();
        let params =
            json!({"name": request.name, "arguments": request.arguments.unwrap_or_default()});
        let result = if self.sender.try_send(ToolRequest { params, reply }).is_err() {
            Err("The editor is busy. Try again once the current operation ends.".into())
        } else {
            match tokio::time::timeout(Duration::from_secs(8), wait).await {
                Ok(Ok(result)) => result,
                Ok(Err(_)) => Err("The editor closed the request".into()),
                Err(_) => Err("The editor did not respond in time. Inspect the scene before retrying an edit.".into()),
            }
        };
        Ok(match result {
            Ok(value) => CallToolResult::success(vec![ContentBlock::text(value.to_string())]),
            Err(error) => CallToolResult::error(vec![ContentBlock::text(error)]),
        }
        .into())
    }
}

async fn authenticate(State(expected): State<String>, request: Request, next: Next) -> Response {
    if request.headers().contains_key(header::ORIGIN) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let valid = request
        .headers()
        .get(header::AUTHORIZATION)
        .is_some_and(|actual| {
            let actual = actual.as_bytes();
            let expected = expected.as_bytes();
            actual.len() == expected.len()
                && actual
                    .iter()
                    .zip(expected)
                    .fold(0, |difference, (a, b)| difference | (a ^ b))
                    == 0
        });
    if !valid {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    next.run(request).await
}

pub fn start() -> io::Result<Option<HttpInput>> {
    if !std::env::args().any(|arg| arg == "--mcp-http") {
        return Ok(None);
    }
    let token = std::env::var("VORBE_MCP_TOKEN")
        .ok()
        .filter(|token| {
            (32..=256).contains(&token.len()) && token.bytes().all(|c| c.is_ascii_graphic())
        })
        .ok_or_else(|| {
            io::Error::other("Set VORBE_MCP_TOKEN to a private token of 32–256 characters")
        })?;
    let mut args = std::env::args().skip(1);
    let project = args
        .find(|arg| arg == "--project")
        .and_then(|_| args.next())
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
        .ok_or_else(|| {
            io::Error::other("Pass --project with the project directory to enable MCP HTTP")
        })?
        .canonicalize()?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, PORT))?;
    listener.set_nonblocking(true)?;
    let (sender, requests) = mpsc::channel(32);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    std::thread::Builder::new()
        .name("vorbe-mcp-http".into())
        .spawn(move || {
            runtime.block_on(async move {
                let result = async {
                    let listener = tokio::net::TcpListener::from_std(listener)?;
                    let service = StreamableHttpService::new(
                        move || {
                            Ok(HttpHandler {
                                sender: sender.clone(),
                            })
                        },
                        Arc::new(LocalSessionManager::default()),
                        StreamableHttpServerConfig::default()
                            .with_legacy_session_mode(false)
                            .with_json_response(true)
                            .with_max_request_body_bytes(MAX_BODY_BYTES)
                            .with_allowed_hosts(["127.0.0.1"]),
                    );
                    let app = Router::new()
                        .route_service("/mcp", service)
                        .layer(RequestBodyLimitLayer::new(MAX_BODY_BYTES))
                        .layer(middleware::from_fn_with_state(
                            format!("Bearer {token}"),
                            authenticate,
                        ));
                    axum::serve(listener, app).await
                }
                .await;
                if let Err(error) = result {
                    bevy::log::error!("MCP HTTP stopped: {error}");
                }
            });
        })?;

    Ok(Some(HttpInput {
        requests,
        project,
        endpoint: format!("http://127.0.0.1:{PORT}/mcp"),
        announced: false,
    }))
}

pub fn process(world: &mut World) {
    let Some(mut input) = world.get_resource_mut::<HttpInput>() else {
        return;
    };
    let endpoint = (!input.announced).then(|| input.endpoint.clone());
    input.announced = true;
    let requests: Vec<_> = std::iter::from_fn(|| input.requests.try_recv().ok())
        .take(8)
        .collect();
    let project = (!requests.is_empty()).then(|| input.project.clone());
    if let Some(endpoint) = endpoint {
        world
            .resource_mut::<crate::scene::ViewerState>()
            .log(format!("MCP HTTP listening on {endpoint}"));
    }
    for request in requests {
        if request.reply.is_closed() {
            continue;
        }
        if world.resource::<crate::project::ProjectSession>().root() != project.as_deref() {
            let _ = request.reply.send(Err(
                "Open the project the editor was started with to use MCP over HTTP".into(),
            ));
        } else {
            let result = bridge::call_from_agent(world, &request.params);
            let mut agent = world.resource_mut::<bridge::AgentSession>();
            if matches!(
                agent.connection,
                bridge::Connection::Waiting
                    | bridge::Connection::Disabled
                    | bridge::Connection::Disconnected
            ) {
                agent.connection = bridge::Connection::Connected;
                agent.client_name = "MCP HTTP".to_owned();
            }
            agent.last_tool = Some((
                request.params["name"]
                    .as_str()
                    .unwrap_or("")
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(80)
                    .collect(),
                result.is_ok(),
            ));
            let _ = request.reply.send(result);
        }
    }
}
