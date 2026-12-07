//! Template setup script.
//!
//! Run this after cloning the template to customize it for your project. It will:
//!   1. Ask for your project details
//!   2. Ask which components you want to keep
//!   3. Rename types and crate names
//!   4. Replace placeholder values throughout the codebase
//!   5. Delete unused components
//!   6. Delete itself when done
//!
//! Usage (from the `rust/` directory):
//!   cargo run --example setup_template

use std::fs;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process;

struct Component {
    key: &'static str,
    name: &'static str,
    description: &'static str,
    module: &'static str,
    exports: &'static [&'static str],
}

const COMPONENTS: &[Component] = &[
    Component {
        key: "tool",
        name: "Tool",
        description: "Add capabilities to agents using the #[tool] macro",
        module: "tool",
        exports: &["TemplateTool"],
    },
    Component {
        key: "model",
        name: "Model Provider",
        description: "Integrate custom LLM APIs",
        module: "model",
        exports: &["TemplateModel", "TemplateModelConfig"],
    },
    Component {
        key: "plugin",
        name: "Plugin",
        description: "Extend agent behavior with hooks and tools in a composable package",
        module: "plugin",
        exports: &["TemplatePlugin"],
    },
    Component {
        key: "intervention",
        name: "Intervention",
        description: "Add composable control handlers for authorization, guardrails, and steering",
        module: "intervention",
        exports: &["TemplateIntervention"],
    },
    Component {
        key: "conversation_manager",
        name: "Conversation Manager",
        description: "Control context window and message history",
        module: "conversation_manager",
        exports: &["TemplateConversationManager"],
    },
    Component {
        key: "memory_store",
        name: "Memory Store",
        description: "Give agents cross-session knowledge via a search backend",
        module: "memory_store",
        exports: &["TemplateMemoryStore", "TemplateMemoryStoreConfig"],
    },
    Component {
        key: "storage",
        name: "Storage",
        description: "Persist sessions, offloaded context, and other data under string keys",
        module: "storage",
        exports: &["TemplateStorage", "TemplateStorageConfig"],
    },
];

const HOISTED_DEPENDABOT: &str = "\
# Dependabot configuration. Weekly polling with a cooldown so we don't churn
# on same-day releases; majors wait 30 days so a human can vet breaking
# changes. Minor/patch updates arrive as one grouped PR; majors, and strands
# bumps (pre-1.0, so 0.1 -> 0.2 is breaking), arrive individually.
version: 2
updates:
  - package-ecosystem: 'cargo'
    directory: '/'
    schedule:
      interval: 'weekly'
    open-pull-requests-limit: 100
    labels:
      - 'dependencies'
    commit-message:
      prefix: ci
    cooldown:
      default-days: 5
      semver-major-days: 30
      semver-minor-days: 7
      semver-patch-days: 3
    groups:
      minor-and-patch:
        applies-to: version-updates
        exclude-patterns:
          - 'strands'
        update-types:
          - 'minor'
          - 'patch'
      # Major updates aren't matched by any group, so they get individual PRs.
  - package-ecosystem: 'github-actions'
    directory: '/'
    schedule:
      interval: 'weekly'
    open-pull-requests-limit: 100
    commit-message:
      prefix: ci
    cooldown:
      default-days: 5
      semver-major-days: 30
      semver-minor-days: 7
      semver-patch-days: 3
";

struct Prompter {
    lines: io::Lines<io::StdinLock<'static>>,
}

impl Prompter {
    fn ask(&mut self, question: &str, default: &str) -> String {
        let suffix = if default.is_empty() {
            String::new()
        } else {
            format!(" [{default}]")
        };
        print!("{question}{suffix}: ");
        io::stdout().flush().ok();
        let line = self.lines.next().and_then(Result::ok).unwrap_or_default();
        // Echo piped answers so non-interactive logs stay readable.
        if !io::stdin().is_terminal() {
            println!("{line}");
        }
        let answer = line.trim();
        if answer.is_empty() {
            default.to_owned()
        } else {
            answer.to_owned()
        }
    }
}

/// Splits on `-`, `_`, spaces and camelCase boundaries, so `MyCo` and `my-co` agree.
fn words(name: &str) -> Vec<String> {
    let chars: Vec<char> = name.chars().collect();
    let mut spaced = String::new();
    for (i, &c) in chars.iter().enumerate() {
        let previous = i.checked_sub(1).map(|j| chars[j]);
        let next = chars.get(i + 1);
        let after_word = previous.is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit());
        // Ends an acronym: the `K` in `AWSKey`.
        let ends_acronym = previous.is_some_and(|p| p.is_ascii_uppercase())
            && next.is_some_and(char::is_ascii_lowercase);
        if c.is_ascii_uppercase() && (after_word || ends_acronym) {
            spaced.push(' ');
        }
        spaced.push(c.to_ascii_lowercase());
    }
    spaced
        .split(['-', '_', ' '])
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

fn to_pascal_case(name: &str) -> String {
    words(name)
        .iter()
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().chain(chars).collect::<String>())
                .unwrap_or_default()
        })
        .collect()
}

/// Replaces every key in one left-to-right pass, longest key first, so a replacement value is
/// never matched again (`my-template` would otherwise become `MyMyTemplateModel`).
fn apply_replacements(value: &str, replacements: &[(String, String)]) -> String {
    let mut sorted: Vec<_> = replacements.iter().collect();
    sorted.sort_by_key(|(old, _)| std::cmp::Reverse(old.len()));
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(c) = rest.chars().next() {
        match sorted
            .iter()
            .find(|(old, _)| rest.starts_with(old.as_str()))
        {
            Some((old, new)) => {
                out.push_str(new);
                rest = &rest[old.len()..];
            }
            None => {
                out.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    out
}

fn exit_with(message: &str) -> ! {
    eprintln!("❌ {message}");
    process::exit(1)
}

fn remove(path: impl AsRef<Path>) {
    let path = path.as_ref();
    let result = if path.is_dir() {
        fs::remove_dir_all(path)
    } else if path.exists() {
        fs::remove_file(path)
    } else {
        return;
    };
    match result {
        Ok(()) => println!("  ✓ Removed {}", path.display()),
        Err(error) => exit_with(&format!("Could not remove {}: {error}", path.display())),
    }
}

fn read(path: impl AsRef<Path>) -> String {
    let path = path.as_ref();
    fs::read_to_string(path)
        .unwrap_or_else(|error| exit_with(&format!("Could not read {}: {error}", path.display())))
}

fn write(path: impl AsRef<Path>, content: &str) {
    let path = path.as_ref();
    fs::write(path, content)
        .unwrap_or_else(|error| exit_with(&format!("Could not write {}: {error}", path.display())));
}

fn select_components(prompter: &mut Prompter) -> Vec<&'static Component> {
    println!("\nWhich components do you want to include?\n");
    for (i, component) in COMPONENTS.iter().enumerate() {
        println!(
            "  {}. {} - {}",
            i + 1,
            component.name,
            component.description
        );
    }
    let selection = prompter.ask("\nEnter numbers separated by commas (e.g., 1,2)", "1");
    let selected: Vec<_> = COMPONENTS
        .iter()
        .enumerate()
        .filter(|(i, _)| {
            selection
                .split(',')
                .any(|part| part.trim().parse::<usize>() == Ok(i + 1))
        })
        .map(|(_, component)| component)
        .collect();
    if selected.is_empty() {
        exit_with("No valid components selected");
    }
    selected
}

fn build_replacements(
    name: &str,
    author: &str,
    email: &str,
    github: &str,
    description: &str,
) -> Vec<(String, String)> {
    let kebab = words(name).join("-");
    let snake = words(name).join("_");
    let pascal = to_pascal_case(name);
    let mut replacements: Vec<(String, String)> = vec![
        ("strands-template".into(), format!("strands-{kebab}")),
        ("strands_template".into(), format!("strands_{snake}")),
        ("template-plugin".into(), format!("{kebab}-plugin")),
        (
            "template-intervention".into(),
            format!("{kebab}-intervention"),
        ),
        (
            "template-conversation-manager".into(),
            format!("{kebab}-conversation-manager"),
        ),
        (
            "template_plugin_tool".into(),
            format!("{snake}_plugin_tool"),
        ),
        ("template_tool".into(), format!("{snake}_tool")),
    ];
    for type_name in [
        "TemplateModelConfig",
        "TemplateModel",
        "TemplatePluginTool",
        "TemplatePlugin",
        "TemplateIntervention",
        "TemplateConversationManager",
        "TemplateMemoryStoreConfig",
        "TemplateMemoryStore",
        "TemplateStorageConfig",
        "TemplateStorage",
        "TemplateTool",
    ] {
        replacements.push((type_name.into(), type_name.replacen("Template", &pascal, 1)));
    }
    replacements.extend([
        ("Your Name".into(), author.into()),
        ("your.email@example.com".into(), email.into()),
        ("yourusername".into(), github.into()),
        ("Your package description".into(), description.into()),
    ]);
    replacements
}

fn component_files(component: &Component) -> [PathBuf; 2] {
    [
        Path::new("src").join(format!("{}.rs", component.module)),
        Path::new("tests").join(format!("{}.rs", component.module)),
    ]
}

fn write_lib_file(selected: &[&Component], replacements: &[(String, String)]) {
    // rustfmt orders modules and imports by name.
    let mut selected = selected.to_vec();
    selected.sort_by_key(|component| component.module);
    let mut lib = String::from("//! Strands package.\n\n");
    for component in &selected {
        lib.push_str(&format!("pub mod {};\n", component.module));
    }
    lib.push('\n');
    for component in &selected {
        let exports: Vec<_> = component
            .exports
            .iter()
            .map(|export| apply_replacements(export, replacements))
            .collect();
        let exports = match exports.as_slice() {
            [single] => single.clone(),
            many => format!("{{{}}}", many.join(", ")),
        };
        lib.push_str(&format!("pub use {}::{exports};\n", component.module));
    }
    write("src/lib.rs", &lib);
    println!("  ✓ Wrote src/lib.rs");
}

fn strip_monorepo_from_readme() {
    let mut out = Vec::new();
    // The "Run the setup script" section walks users through a script that has self-deleted by
    // the time they read this README, so drop it and renumber the next heading.
    let mut skip_setup_section = false;
    for line in read("README.md").lines() {
        if line.starts_with("### 2. Run the setup script") {
            skip_setup_section = true;
            continue;
        }
        if skip_setup_section {
            if line.starts_with("### ") {
                skip_setup_section = false;
                out.push(line.replacen("### 3. ", "### 2. ", 1));
            }
            continue;
        }
        if line.contains("This is the Rust part of the") {
            continue;
        }
        if line.contains("Apache 2.0 — see [LICENSE](../LICENSE)") {
            out.push("Apache 2.0 — see [LICENSE](LICENSE) for details.".to_owned());
            continue;
        }
        out.push(
            line.replace("cd your-repo-name/rust", "cd your-repo-name")
                .replace(
                    "tag prefixed `rust-v` (e.g. `rust-v0.1.0`)",
                    "tag prefixed `v` (e.g. `v0.1.0`)",
                )
                .replace(
                    " The prefix lets the monorepo distinguish its language releases.",
                    "",
                )
                .replace("`rust-v0.1.0`", "`v0.1.0`")
                .replace("`publish-rust.yml`", "`publish.yml`"),
        );
    }
    write("README.md", &(out.join("\n") + "\n"));
    println!("  ✓ De-monorepoized README.md");
}

/// Drops every `paths:` filter list under the workflow triggers.
fn drop_path_filters(workflow: &str) -> String {
    let mut out = Vec::new();
    let mut in_paths = false;
    for line in workflow.lines() {
        if line == "    paths:" {
            in_paths = true;
            continue;
        }
        if in_paths && line.starts_with("      - ") {
            continue;
        }
        in_paths = false;
        out.push(line);
    }
    out.join("\n") + "\n"
}

/// Drops the `check-tag` job and the gate on it, so every release publishes.
fn drop_check_tag(workflow: &str) -> String {
    let mut out = Vec::new();
    let mut in_check_tag = false;
    for line in workflow.lines() {
        if line == "  check-tag:" {
            in_check_tag = true;
            continue;
        }
        if in_check_tag {
            if line.starts_with("  ") && !line.starts_with("   ") {
                in_check_tag = false;
            } else {
                continue;
            }
        }
        if line == "    needs: check-tag" || line.starts_with("    if: needs.check-tag.") {
            continue;
        }
        out.push(line);
    }
    out.join("\n") + "\n"
}

fn drop_header_comment(workflow: &str) -> String {
    let mut out = Vec::new();
    let mut lines = workflow.lines().peekable();
    while let Some(line) = lines.next() {
        if line.starts_with("# Triggered when") {
            while lines.peek().is_some_and(|next| next.starts_with("# ")) {
                lines.next();
            }
            continue;
        }
        out.push(line);
    }
    out.join("\n") + "\n"
}

fn hoist_workflows() {
    let workflows = Path::new("../.github/workflows");
    let defaults = "\ndefaults:\n  run:\n    working-directory: rust\n";

    let ci_src = workflows.join("ci-rust.yml");
    if ci_src.exists() {
        let ci = read(&ci_src)
            .replacen("name: CI - Rust", "name: CI", 1)
            .replacen(defaults, "", 1);
        write(workflows.join("ci.yml"), &drop_path_filters(&ci));
        remove(&ci_src);
    }

    let publish_src = workflows.join("publish-rust.yml");
    if publish_src.exists() {
        let publish = read(&publish_src)
            .replacen(
                "name: Publish Rust to crates.io",
                "name: Publish to crates.io",
                1,
            )
            .replacen(defaults, "", 1);
        write(
            workflows.join("publish.yml"),
            &drop_check_tag(&drop_header_comment(&publish)),
        );
        remove(&publish_src);
    }
}

fn hoist_to_root() {
    let entries = fs::read_dir(".")
        .unwrap_or_else(|error| exit_with(&format!("Could not list rust/: {error}")));
    for entry in entries.flatten() {
        let name = entry.file_name();
        // The running setup binary may live under target/, which some platforms cannot move.
        if name == "target" {
            continue;
        }
        let destination = Path::new("..").join(&name);
        remove(&destination);
        fs::rename(entry.path(), &destination).unwrap_or_else(|error| {
            exit_with(&format!(
                "Could not move {}: {error}",
                name.to_string_lossy()
            ))
        });
    }
    std::env::set_current_dir("..")
        .unwrap_or_else(|error| exit_with(&format!("Could not enter the repo root: {error}")));
    println!("  ✓ Hoisted rust/ contents to repo root");
}

/// Fails harmlessly where the running binary's directory is locked.
fn remove_rust_dir() -> bool {
    fs::remove_dir_all("rust").is_ok()
}

fn drop_monorepo_siblings(prompter: &mut Prompter) -> bool {
    println!();
    let answer = prompter.ask(
        "Drop the Python and TypeScript templates and hoist this package to the repo root? (y/n)",
        "y",
    );
    if !answer.eq_ignore_ascii_case("y") {
        return false;
    }
    for target in [
        "../python",
        "../typescript",
        "../.github/workflows/ci-python.yml",
        "../.github/workflows/publish-python.yml",
        "../.github/workflows/ci-typescript.yml",
        "../.github/workflows/publish-typescript.yml",
        "../README.md",
    ] {
        remove(target);
    }
    strip_monorepo_from_readme();
    if Path::new("../.github/dependabot.yml").exists() {
        write("../.github/dependabot.yml", HOISTED_DEPENDABOT);
        println!("  ✓ De-monorepoized ../.github/dependabot.yml");
    }
    hoist_workflows();
    hoist_to_root();
    true
}

fn main() {
    // Read at run time: `cargo run` sets it, and a compile-time value goes stale if the checkout moves.
    if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
        std::env::set_current_dir(&manifest_dir)
            .unwrap_or_else(|error| exit_with(&format!("Could not enter {manifest_dir}: {error}")));
    }
    if !Path::new("examples/setup_template.rs").exists() {
        exit_with(
            "Run this from the template's rust/ directory: cargo run --example setup_template",
        );
    }
    let mut prompter = Prompter {
        lines: io::stdin().lock().lines(),
    };

    println!("\n🔧 Strands Template Setup\n");
    println!("This will customize the template for your project.\n");

    let name = prompter.ask("Package name (e.g., 'google', 'aws', 'slack')", "");
    if !name.starts_with(|c: char| c.is_ascii_alphabetic())
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ' '))
    {
        exit_with(
            "Package name must start with a letter and use only ASCII letters, digits, '-', '_' or spaces",
        );
    }
    let pascal = to_pascal_case(&name);
    println!("\n  Crate:  strands-{}", words(&name).join("-"));
    println!("  Types:  {pascal}Model, {pascal}Plugin, etc.");

    let selected = select_components(&mut prompter);
    let selected_names: Vec<_> = selected.iter().map(|component| component.name).collect();
    println!("\n  Selected: {}", selected_names.join(", "));

    println!();
    let author = prompter.ask("Author name", "Your Name");
    let email = prompter.ask("Author email", "your.email@example.com");
    let github = prompter.ask("GitHub username", "yourusername");
    let description = prompter.ask(
        "Package description",
        &format!("Strands Agents components for {name}"),
    );

    println!("\n{}", "=".repeat(50));
    if !prompter
        .ask("\nProceed with setup? (y/n)", "y")
        .eq_ignore_ascii_case("y")
    {
        println!("Setup cancelled.");
        return;
    }
    let replacements = build_replacements(&name, &author, &email, &github, &description);

    println!("\n⏳ Setting up project...\n");
    let mut files = vec![PathBuf::from("Cargo.toml"), PathBuf::from("README.md")];
    files.extend(
        selected
            .iter()
            .flat_map(|component| component_files(component)),
    );
    for file in files.iter().filter(|file| file.exists()) {
        write(file, &apply_replacements(&read(file), &replacements));
        println!("  ✓ Updated {}", file.display());
    }

    println!("\n🗑️  Removing unused components...");
    for component in COMPONENTS
        .iter()
        .filter(|component| !selected.iter().any(|kept| kept.key == component.key))
    {
        component_files(component).iter().for_each(remove);
    }
    write_lib_file(&selected, &replacements);

    println!("\n🧹 Cleaning up...");
    remove("examples/setup_template.rs");
    if fs::read_dir("examples").is_ok_and(|mut entries| entries.next().is_none()) {
        remove("examples");
    }
    for target in [
        "../CODE_OF_CONDUCT.md",
        "../CONTRIBUTING.md",
        "../NOTICE",
        // Exercises the setup scripts, which self-delete — meaningless in generated repos.
        "../.github/workflows/ci-setup.yml",
    ] {
        remove(target);
    }

    let hoisted = drop_monorepo_siblings(&mut prompter);
    let rust_dir_left = hoisted && !remove_rust_dir();
    // The new names change line lengths; reformat so `cargo fmt --check` passes.
    if !process::Command::new("cargo")
        .arg("fmt")
        .status()
        .is_ok_and(|status| status.success())
    {
        println!("\n⚠️  `cargo fmt` failed; run it before your first commit.");
    }

    println!("\n✅ Setup complete!\n");
    if hoisted {
        println!(
            "⚠️  Your shell is still in the now-deleted rust/ directory. Run `cd ..` before continuing.\n"
        );
    }
    if rust_dir_left {
        println!("⚠️  Delete the leftover rust/ directory; it only holds build output.\n");
    }
    println!("Next steps:");
    println!("  1. Review the generated files");
    println!("  2. Run checks: cargo fmt --check && cargo clippy --all-targets && cargo test");
    println!("  3. Start implementing your components");
    println!();
}
