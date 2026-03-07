//! MCP server for safe git operations.
//!
//! Exposes git commands as MCP tools organized into two subgroups:
//! - **git-read**: diff, log, show, blame, ls-files (read-only)
//! - **git-write**: add, commit, push (mutations, never --force)
//!
//! Communicates over stdio using the MCP protocol.

mod commands;
mod safety;

use std::env;

use rmcp::{
    handler::server::router::tool::ToolRouter,
    handler::server::wrapper::Parameters,
    model::*,
    tool, tool_handler, tool_router,
    transport::stdio,
    ErrorData as McpError, ServerHandler, ServiceExt,
};
use schemars::JsonSchema;
use serde::Deserialize;

// =============================================================================
// Tool parameter types
// =============================================================================

#[derive(Debug, Deserialize, JsonSchema)]
struct DiffParams {
    /// Repository path. Defaults to SPACE_DIR or current directory.
    repo_path: Option<String>,
    /// Ref or commit to diff against (e.g. "HEAD~1", "main").
    target: Option<String>,
    /// Show staged (cached) changes instead of unstaged.
    #[serde(default)]
    staged: bool,
    /// Specific file paths to diff.
    #[serde(default)]
    paths: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct LogParams {
    /// Repository path. Defaults to SPACE_DIR or current directory.
    repo_path: Option<String>,
    /// Maximum number of commits to show (default: 20, max: 200).
    #[serde(default = "default_max_count")]
    max_count: u32,
    /// Use compact one-line format.
    #[serde(default)]
    oneline: bool,
    /// Branch, tag, or commit ref to start from.
    target: Option<String>,
    /// Limit to commits affecting these paths.
    #[serde(default)]
    paths: Vec<String>,
}

fn default_max_count() -> u32 {
    20
}

#[derive(Debug, Deserialize, JsonSchema)]
struct ShowParams {
    /// Repository path. Defaults to SPACE_DIR or current directory.
    repo_path: Option<String>,
    /// Commit hash, tag, or ref to show (default: HEAD).
    #[serde(default = "default_head")]
    revision: String,
    /// Only show file stats, not the full diff.
    #[serde(default)]
    stat_only: bool,
}

fn default_head() -> String {
    "HEAD".into()
}

#[derive(Debug, Deserialize, JsonSchema)]
struct BlameParams {
    /// Repository path. Defaults to SPACE_DIR or current directory.
    repo_path: Option<String>,
    /// File to blame.
    file: String,
    /// Start line number (1-indexed).
    line_start: Option<u32>,
    /// End line number (1-indexed, inclusive).
    line_end: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct LsFilesParams {
    /// Repository path. Defaults to SPACE_DIR or current directory.
    repo_path: Option<String>,
    /// Glob pattern to filter files (e.g. "*.rs", "src/**").
    pattern: Option<String>,
    /// Show untracked files (with standard exclusions).
    #[serde(default)]
    others: bool,
    /// Show modified tracked files.
    #[serde(default)]
    modified: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct AddParams {
    /// Repository path. Defaults to SPACE_DIR or current directory.
    repo_path: Option<String>,
    /// File paths to stage.
    paths: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct CommitParams {
    /// Repository path. Defaults to SPACE_DIR or current directory.
    repo_path: Option<String>,
    /// Commit message.
    message: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct PushParams {
    /// Repository path. Defaults to SPACE_DIR or current directory.
    repo_path: Option<String>,
    /// Remote name (default: origin).
    remote: Option<String>,
    /// Branch to push.
    branch: Option<String>,
}

// =============================================================================
// MCP Server
// =============================================================================

/// Resolve the repository path from params or environment.
fn resolve_repo_path(param: Option<&str>) -> String {
    param
        .map(String::from)
        .or_else(|| env::var("SPACE_DIR").ok())
        .unwrap_or_else(|| ".".into())
}

#[derive(Clone)]
struct GitServer {
    tool_router: ToolRouter<Self>,
}

#[tool_router(router = tool_router)]
impl GitServer {
    fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    // === Read tools (git-read subgroup) ===

    #[tool(
        name = "git_diff",
        description = "Show changes between commits, index, or working tree. Supports staged vs unstaged diffs, commit comparisons, and path filtering."
    )]
    async fn diff(
        &self,
        Parameters(params): Parameters<DiffParams>,
    ) -> Result<CallToolResult, McpError> {
        let repo = resolve_repo_path(params.repo_path.as_deref());
        match commands::diff::git_diff(
            &repo,
            params.target.as_deref(),
            params.staged,
            &params.paths,
        ) {
            Ok(output) => Ok(CallToolResult::success(vec![Content::text(output)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e)])),
        }
    }

    #[tool(
        name = "git_log",
        description = "Show commit history. Returns commit hash, author, date, and message. Supports filtering by path and ref."
    )]
    async fn log(
        &self,
        Parameters(params): Parameters<LogParams>,
    ) -> Result<CallToolResult, McpError> {
        let repo = resolve_repo_path(params.repo_path.as_deref());
        match commands::log::git_log(
            &repo,
            params.max_count,
            params.oneline,
            params.target.as_deref(),
            &params.paths,
        ) {
            Ok(output) => Ok(CallToolResult::success(vec![Content::text(output)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e)])),
        }
    }

    #[tool(
        name = "git_show",
        description = "Show the contents and diff of a specific commit, tag, or other git object."
    )]
    async fn show(
        &self,
        Parameters(params): Parameters<ShowParams>,
    ) -> Result<CallToolResult, McpError> {
        let repo = resolve_repo_path(params.repo_path.as_deref());
        match commands::show::git_show(&repo, &params.revision, params.stat_only) {
            Ok(output) => Ok(CallToolResult::success(vec![Content::text(output)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e)])),
        }
    }

    #[tool(
        name = "git_blame",
        description = "Show what revision and author last modified each line of a file. Optionally restrict to a line range."
    )]
    async fn blame(
        &self,
        Parameters(params): Parameters<BlameParams>,
    ) -> Result<CallToolResult, McpError> {
        let repo = resolve_repo_path(params.repo_path.as_deref());
        match commands::blame::git_blame(
            &repo,
            &params.file,
            params.line_start,
            params.line_end,
        ) {
            Ok(output) => Ok(CallToolResult::success(vec![Content::text(output)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e)])),
        }
    }

    #[tool(
        name = "git_ls_files",
        description = "List tracked files in the repository. Can filter by pattern and show untracked or modified files."
    )]
    async fn ls_files(
        &self,
        Parameters(params): Parameters<LsFilesParams>,
    ) -> Result<CallToolResult, McpError> {
        let repo = resolve_repo_path(params.repo_path.as_deref());
        match commands::ls_files::git_ls_files(
            &repo,
            params.pattern.as_deref(),
            params.others,
            params.modified,
        ) {
            Ok(output) => Ok(CallToolResult::success(vec![Content::text(output)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e)])),
        }
    }

    // === Write tools (git-write subgroup) ===

    #[tool(
        name = "git_add",
        description = "Stage files for the next commit. Specify explicit file paths to add."
    )]
    async fn add(
        &self,
        Parameters(params): Parameters<AddParams>,
    ) -> Result<CallToolResult, McpError> {
        let repo = resolve_repo_path(params.repo_path.as_deref());
        match commands::add::git_add(&repo, &params.paths) {
            Ok(output) => Ok(CallToolResult::success(vec![Content::text(output)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e)])),
        }
    }

    #[tool(
        name = "git_commit",
        description = "Create a new commit with the staged changes and the given message."
    )]
    async fn commit(
        &self,
        Parameters(params): Parameters<CommitParams>,
    ) -> Result<CallToolResult, McpError> {
        let repo = resolve_repo_path(params.repo_path.as_deref());
        match commands::commit::git_commit(&repo, &params.message) {
            Ok(output) => Ok(CallToolResult::success(vec![Content::text(output)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e)])),
        }
    }

    #[tool(
        name = "git_push",
        description = "Push committed changes to a remote repository. Force-push is never allowed."
    )]
    async fn push(
        &self,
        Parameters(params): Parameters<PushParams>,
    ) -> Result<CallToolResult, McpError> {
        let repo = resolve_repo_path(params.repo_path.as_deref());
        match commands::push::git_push(
            &repo,
            params.remote.as_deref(),
            params.branch.as_deref(),
        ) {
            Ok(output) => Ok(CallToolResult::success(vec![Content::text(output)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e)])),
        }
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for GitServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some(
                "Safe git operations for AI agents. Tools are split into two groups: \
                 git-read (diff, log, show, blame, ls-files) for read-only operations, \
                 and git-write (add, commit, push) for mutations. \
                 Force-push is never allowed."
                    .into(),
            ),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation {
                name: "mcp-git".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                title: None,
                description: Some(
                    "Safe git operations MCP server for AI agents".into(),
                ),
                icons: None,
                website_url: None,
            },
            ..Default::default()
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("mcp_git=info".parse().unwrap()),
        )
        .with_writer(std::io::stderr)
        .init();

    tracing::info!("Starting mcp-git server v{}", env!("CARGO_PKG_VERSION"));

    // Create and run the MCP server over stdio
    let server = GitServer::new();
    let service = server.serve(stdio()).await.inspect_err(|e| {
        tracing::error!("Failed to start MCP server: {}", e);
    })?;

    service.waiting().await?;
    Ok(())
}
