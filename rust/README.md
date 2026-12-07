<div align="center">
  <div>
    <a href="https://strandsagents.com">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://strandsagents.com/latest/assets/wordmark-github-dark.svg">
        <img src="https://strandsagents.com/latest/assets/wordmark-github-light.svg" alt="Strands" width="320">
      </picture>
    </a>
  </div>
  <h1>Strands Agents Extension Template — Rust</h1>
  <h2>Build and publish custom Rust components for Strands Agents.</h2>
  <p>
    <a href="https://strandsagents.com/">Documentation</a> ◆
    <a href="https://github.com/strands-agents/samples">Samples</a> ◆
    <a href="https://github.com/strands-agents/harness-sdk/tree/main/strands-cli">CLI</a> ◆
    <a href="https://github.com/strands-agents/harness-sdk/tree/main/strands-mcp">MCP Server</a>
    <br>
    Harness (<a href="https://github.com/strands-agents/harness-sdk/tree/main/harness-py">Python</a>, <a href="https://github.com/strands-agents/harness-sdk/tree/main/harness-ts">TypeScript</a>, <a href="https://github.com/strands-agents/harness-sdk/tree/main/harness-rs">Rust</a>) ◆
    SDK (<a href="https://github.com/strands-agents/harness-sdk/tree/main/strands-py">Python</a>, <a href="https://github.com/strands-agents/harness-sdk/tree/main/strands-ts">TypeScript</a>, <a href="https://github.com/strands-agents/harness-sdk/tree/main/strands-rs">Rust</a>) ◆
    <a href="https://github.com/strands-agents/box">Box</a> ◆
    <a href="https://github.com/strands-agents/shell">Shell</a> ◆
    <a href="https://github.com/strands-agents/evals">Evals</a> ◆
    <a href="https://github.com/strands-labs">Labs</a>
  </p>
</div>

This template helps you build and publish custom components for the [Strands Agents Rust SDK](https://github.com/strands-agents/harness-sdk/tree/main/strands-rs/strands) (the [`strands`](https://crates.io/crates/strands) crate). Whether you're creating a new tool, model provider, or storage backend, this directory gives you a starting point with the right structure and conventions.

> This is the Rust part of the [extension-template](../README.md) monorepo. For the Python and TypeScript equivalents, see [`../python/`](../python/) and [`../typescript/`](../typescript/).

## Getting started

### 1. Create your repository

Click "Use this template" on GitHub to create your own repository. Then clone it locally and switch into this directory:

```bash
git clone https://github.com/yourusername/your-repo-name
cd your-repo-name/rust
```

### 2. Run the setup script

The setup script customizes the template for your project. It renames types, updates `Cargo.toml`, writes `src/lib.rs`, and removes components you don't need.

```bash
cargo run --example setup_template
```

You'll be prompted for:

- **Package name** — A short identifier like `amazon`, `slack`, or `redis`. This becomes your crate name (`strands-amazon`, imported as `strands_amazon`).
- **Components** — Which extension points you want to include (tool, model, etc.).
- **Author info** — Your name, email, and GitHub username for `Cargo.toml`.
- **Description** — A one-line description of your crate.

### 3. Build

```bash
cargo build
```

## What's in this template

The template includes skeleton implementations for the Strands extension points the Rust SDK has.

| File | Component | Purpose |
|------|-----------|---------|
| `src/tool.rs` | Tool | Add capabilities to agents using the `#[tool]` macro |
| `src/model.rs` | Model provider | Integrate custom LLM APIs |
| `src/plugin.rs` | Plugin | Extend agent behavior with hooks and tools in a composable package |
| `src/intervention.rs` | Intervention | Add composable control handlers for authorization, guardrails, and steering |
| `src/conversation_manager.rs` | Conversation manager | Control context window and message history |
| `src/memory_store.rs` | Memory store | Give agents cross-session knowledge via a search backend |
| `src/storage.rs` | Storage | Persist sessions, offloaded context, and other data under string keys |

The Rust SDK has no decision model API yet, so unlike the Python and TypeScript templates there is no decision model skeleton. The setup script will remove components you don't select, so you only keep what you need.

The crate depends on `strands` with `default-features = false`, so your users choose which model providers (`bedrock`, `anthropic`, `openai`, ...) to compile in. Enable the features your components need.

## Implementing your components

Each file contains a minimal skeleton. Here's what to implement:

### Tools

Tools let agents interact with external systems and perform actions. Implement your function in `src/tool.rs`. The `#[tool]` macro builds the input schema from the function's arguments and their doc comments, and generates a struct named after the function (`template_tool` becomes `TemplateTool`). Use `#[tools]` on an `impl` block for tools that share state.

- [Creating custom tools](https://strandsagents.com/docs/user-guide/sdk/tools/custom-tools/) - Documentation
- [Tools example](https://github.com/strands-agents/harness-sdk/tree/main/strands-rs/strands/examples/tools.rs) - Function tools, tools with state, and hand-written `Tool` impls
- [http_request](https://github.com/strands-agents/harness-sdk/tree/main/strands-rs/strands/src/vended_tools/http_request) - A vended tool with typed input and output

### Plugins

Plugins bundle hooks and tools into a single package. Implement `init_agent` to register hooks and `get_tools` to contribute tools.

- [Plugins](https://strandsagents.com/docs/user-guide/sdk/plugins/) - Documentation
- The SDK's `SessionManager` and `vended_plugins::skills` are good worked examples.

### Interventions

Intervention handlers are composable control layers for agents. Override lifecycle methods (like `before_tool_call`) to intercept events and return typed decisions: proceed, deny, guide, confirm, or transform. Use them for authorization checks, guardrails, and human-in-the-loop approval.

- [Interventions](https://strandsagents.com/docs/user-guide/sdk/agents/interventions/) - Documentation
- The SDK's [`vended_interventions`](https://github.com/strands-agents/harness-sdk/tree/main/strands-rs/strands/src/vended_interventions) (Cedar authorization, human-in-the-loop approval) are worked examples.

### Model providers

Model providers connect agents to LLM APIs by implementing the `Model` trait. Implement `stream()` to translate between Strands stream events and your provider's wire protocol, and keep the configuration behind interior locking: agents hold models as `Arc<dyn Model>`.

- The SDK's [`BedrockModel`](https://github.com/strands-agents/harness-sdk/tree/main/strands-rs/strands/src/models/bedrock) is the canonical reference implementation.

### Storage

Storage backends persist raw bytes under string keys. Implement `write()`, `read()`, `delete()`, and `list()`. The SDK's `SessionManager` saves sessions through a `Storage`, so implementing one is how you add a session backend such as S3, Redis, or a custom database. Context offloading uses the same trait. Keep `storage_type()` returning a fixed name so archives stay readable across builds.

- [Session management](https://strandsagents.com/docs/user-guide/sdk/agents/session-management/) - Documentation
- [Local file storage](https://github.com/strands-agents/harness-sdk/tree/main/strands-rs/strands/src/storage/local_file_storage.rs) - Implementation example

### Conversation managers

Conversation managers control the context window and how message history grows over time. Implement `reduce()` to edit the agent's messages in place when the context window is at risk.

- The SDK ships [`SlidingWindowConversationManager`](https://github.com/strands-agents/harness-sdk/tree/main/strands-rs/strands/src/conversation_manager/sliding_window_conversation_manager.rs) and [`SummarizingConversationManager`](https://github.com/strands-agents/harness-sdk/tree/main/strands-rs/strands/src/conversation_manager/summarizing_conversation_manager.rs) as references.

### Memory stores

Memory stores give agents cross-session knowledge. A `MemoryManager` searches one or more stores to recall facts and, for writable stores, writes new ones. Implement `search()` to back memory with your own store — a vector database, a managed search service, or any system that retrieves entries by relevance. For writes, implement whichever sinks fit your backend: `add()` writes one extracted memory (all a discrete-entry backend such as a vector DB needs), and `add_messages()` ingests raw conversation turns for backends that extract server-side. Keep each `implements_*` flag in sync with what you implement; the manager reads them to route writes. Store identity and behavior (`name`, `description`, `max_search_results`, `writable`, `extraction`) come from `TemplateMemoryStoreConfig`; add any backend-specific fields there.

- The SDK's [`vended_memory_stores`](https://github.com/strands-agents/harness-sdk/tree/main/strands-rs/strands/src/vended_memory_stores) are worked `MemoryStore` implementations.

## Testing

Run all checks (format, lint, test):

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`strands::testing::MockModel` lets tests run an agent without a live model; see `tests/plugin.rs`.

## Publishing to crates.io

You can publish manually or through GitHub Actions.

### Option 1: GitHub release (recommended)

The included workflow automatically publishes to crates.io when you create a GitHub release with a tag prefixed `rust-v` (e.g. `rust-v0.1.0`). The prefix lets the monorepo distinguish its language releases.

1. Publish the first version manually (Option 2): crates.io only lets you configure trusted publishing for a crate that exists.
2. On crates.io, open your crate's settings and add a trusted publisher: your GitHub repository, workflow `publish-rust.yml`, environment `crates-io`.
3. Create an environment named `crates-io` in your GitHub repository (Settings → Environments). Add required reviewers if you want publishes gated behind approval.
4. Bump the `version` in `Cargo.toml` — the workflow publishes the version that's currently there.
5. Create a release on GitHub with a tag like `rust-v0.1.0`.
6. The workflow runs checks and publishes.

**Note:** If you create a release without configuring the trusted publisher and environment, the workflow will fail. Set this up before your first release.

### Option 2: Manual publish

```bash
cargo test
cargo publish --dry-run
cargo publish
```

## Naming conventions

Follow these conventions so your crate fits the Strands ecosystem:

| Item | Convention | Example |
|------|------------|---------|
| Crate | `strands-{name}` | `strands-amazon` |
| Model type | `{Name}Model` | `AmazonModel` |
| Plugin type | `{Name}Plugin` | `AmazonPlugin` |
| Intervention type | `{Name}Intervention` | `CedarIntervention` |
| Storage type | `{Name}Storage` | `RedisStorage` |
| Conversation manager | `{Name}ConversationManager` | `SummarizingConversationManager` |
| Memory store | `{Name}MemoryStore` | `RedisMemoryStore` |
| Tool function | `{descriptive_name}` (snake_case) | `search_web`, `send_email` |

## Get featured

Help others discover your crate by adding the `strands-agents` topic to your GitHub repository. You can also submit your package to be featured on the Strands website. See [Get Featured](https://strandsagents.com/docs/community/get-featured/) for details.

## Resources

- [Strands Agents documentation](https://strandsagents.com/)
- [Rust SDK](https://github.com/strands-agents/harness-sdk/tree/main/strands-rs/strands) and its [API docs](https://docs.rs/strands)
- [SDK vended tools](https://github.com/strands-agents/harness-sdk/tree/main/strands-rs/strands/src/vended_tools)
- [Community packages](https://strandsagents.com/docs/community/community-packages/)

## Security

See [CONTRIBUTING](../CONTRIBUTING.md#security-issue-notifications) for more information.

## License

Apache 2.0 — see [LICENSE](../LICENSE) for details.
