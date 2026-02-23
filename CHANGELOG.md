# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-02-22

### Added

- `query()` and `query_stream()` free functions for one-shot CLI interactions
- `collect_stream()` helper to collect a `StreamedTurn` into a `Vec<ThreadEvent>`
- `Codex` entry-point struct with `start_thread()` and `resume_thread()`
- `Thread` struct with `run()` (buffered) and `run_streamed()` (streaming) methods
- `Thread::with_approval_callback()` for programmatic exec and patch approval
- `CodexConfig` with typed-builder pattern and configurable timeouts
- `ThreadOptions` with typed-builder pattern covering model, sandbox, approval, reasoning, web search, structured output, images, and local providers
- `TurnOptions` with per-turn output schema override and `CancellationToken` support
- `SandboxPolicy` enum: `Restricted`, `WorkspaceWrite`, `DangerFullAccess`
- `ApprovalPolicy` enum: `Never`, `OnRequest`, `UnlessTrusted`
- `ReasoningEffort` enum: `Minimal`, `Low`, `Medium`, `High`, `XHigh`
- `WebSearchMode` enum: `Disabled`, `Cached`, `Live`
- `OutputSchema` enum: `Inline` (JSON value auto-written to temp file) and `File`
- `ConfigOverrides` enum: `Flat` (key-value pairs) and `Json` (nested, auto-flattened to dot-notation)
- `ThreadEvent` with full item lifecycle: `ItemStarted` → `ItemUpdated` → `ItemCompleted`
- `ThreadItem` variants: `AgentMessage`, `Reasoning`, `CommandExecution`, `FileChange`, `McpToolCall`, `WebSearch`, `TodoList`, `Error`
- `ApprovalCallback` async trait with `ApprovalDecision`: `Approved`, `ApprovedForSession`, `Denied`, `Abort`
- `CliTransport` for spawning and communicating with the Codex CLI via JSONL stdio
- `MockTransport`, event builders, and fixtures behind the `testing` feature flag
- CLI discovery via `find_cli()` with priority-ordered platform-specific path search
- Version checking via `check_version()` with configurable timeout
- Cross-platform support: macOS, Linux, Windows
- Stderr callback for capturing CLI debug output

[Unreleased]: https://github.com/pomdotdev/codex-cli-sdk/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/pomdotdev/codex-cli-sdk/releases/tag/v0.1.0
