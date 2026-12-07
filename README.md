<div align="center">
  <div>
    <a href="https://strandsagents.com">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://strandsagents.com/latest/assets/wordmark-github-dark.svg">
        <img src="https://strandsagents.com/latest/assets/wordmark-github-light.svg" alt="Strands" width="320">
      </picture>
    </a>
  </div>
  <h1>Strands Agents Extension Template</h1>
  <h2>Build and publish custom components for Strands Agents.</h2>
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

This monorepo contains starter templates for building custom Strands Agents extensions in three languages. Each template gives you skeletons for the major extension points, an interactive setup script that customizes the project for your package, and CI/publish workflows wired up to PyPI, npm, or crates.io.

| Language   | Directory                  | Package registry | SDK                                                      |
|------------|----------------------------|------------------|----------------------------------------------------------|
| Python     | [`python/`](./python)      | PyPI             | [`strands-agents`](https://pypi.org/project/strands-agents/) |
| TypeScript | [`typescript/`](./typescript) | npm           | [`@strands-agents/sdk`](https://www.npmjs.com/package/@strands-agents/sdk) |
| Rust       | [`rust/`](./rust)          | crates.io        | [`strands`](https://crates.io/crates/strands)            |

## Getting started

1. Click **Use this template** on GitHub to create your own repository.
2. Clone it locally and decide which language you're targeting.
3. Open the corresponding subdirectory and follow its README:
   - Python → [`python/README.md`](./python/README.md)
   - TypeScript → [`typescript/README.md`](./typescript/README.md)
   - Rust → [`rust/README.md`](./rust/README.md)

You can keep several subprojects in the same repo if your package ships in more than one language, or delete the directories you don't need.

## What's in each template

The templates expose the same Strands extension points so you can pick whichever fits your use case (the Rust SDK has no decision model API yet, so the Rust template has the other seven):

| Component            | Purpose                                                |
|----------------------|--------------------------------------------------------|
| Tool                 | Add capabilities to agents using the `tool` primitive  |
| Model provider       | Integrate custom LLM APIs                              |
| Plugin               | Bundle hooks and tools into a composable package       |
| Intervention         | Add composable control handlers for authorization, guardrails, and steering |
| Conversation manager | Control context window and message history            |
| Memory store         | Give agents cross-session knowledge via a search backend |
| Storage              | Persist sessions, offloaded context, and other data under string keys |
| Decision model       | Answer closed questions over agent state through a decision API |

The interactive setup script in each subdirectory removes the components you don't select, renames everything to your package name, and wires up `pyproject.toml` / `package.json` / `Cargo.toml` accordingly.

## Releases and tags

Releases are scoped per language so each language in this monorepo can ship independently:

| Tag prefix    | Workflow                                        | Publishes to |
|---------------|-------------------------------------------------|--------------|
| `python-v*`   | [`publish-python.yml`](.github/workflows/publish-python.yml)         | PyPI         |
| `typescript-v*` | [`publish-typescript.yml`](.github/workflows/publish-typescript.yml) | npm          |
| `rust-v*`     | [`publish-rust.yml`](.github/workflows/publish-rust.yml)             | crates.io    |

When the setup script hoists your chosen language to the repo root, it drops the per-language prefix scheme automatically — generated repos use the standard `v*` tag form.

## License

Apache 2.0 — see [LICENSE](LICENSE) for details.
