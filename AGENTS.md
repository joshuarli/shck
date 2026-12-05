# shuck

Shuck is a shell script linter, formatter, and managed shell runner written in Rust. It is a clean-room reimplementation of ShellCheck: never read ShellCheck source, wiki pages, or diagnostic wording; the ShellCheck binary is only a black-box oracle. See [development](docs/development.md#clean-room-policy).

Crates: `crates/shuck-ast`, `crates/shuck-benchmark`, `crates/shuck-cache`, `crates/shuck-cli`, `crates/shuck-config`, `crates/shuck-discover`, `crates/shuck-formatter`, `crates/shuck-indexer`, `crates/shuck-linter`, `crates/shuck-parser`, `crates/shuck-run`, `crates/shuck-semantic`. Roles are in [architecture](docs/architecture.md#crates).

## Commands

```sh
make build                 # cargo build
make test                  # cargo test
make check                 # clippy, cargo shear, script checks
cargo run -p shuck-cli -- check script.sh
cargo test -p shuck-linter -- test_name
```

The workspace pins `nightly-2026-09-15` in `rust-toolchain.toml`. Fuzz targets use `cargo +nightly`.

## Verification

`make clean` removes `./target` and refuses symlinked outputs.

- `make test`: warm 14.88 s (macOS, 2026-11-19); workspace unit, integration and doc tests. `make check`: warm 0.45 s to failure (macOS, 2026-11-19); clippy passed, Nix unavailable before cargo shear and script checks. It protects lint, dependency usage and script checks; `make check-scripts` passed independently. No `make lint` target.
- CLI flags, exit codes, JSON and config formats: `crates/shuck-cli/tests/integration_test.rs`; managed shell commands: `crates/shuck-cli/tests/run_cli.rs`.
- Parser and linter Rust APIs: crate unit tests; supported API and consumers: [Rust API](docs/rust-api-compatibility.md). Formatter output: `crates/shuck-formatter/tests/format_cases.rs`. No network endpoint contract.
- Performance: `crates/shuck-benchmark` rustybench workloads (vendored fixture revisions: `crates/shuck-benchmark/resources/manifest.json`); the tiered entrypoint and gate are unqualified. Large corpus and Full tier are not Ground checks.
- Components below partition Rust modules for Types, Tests and Dead code; ranges are inclusive initial letters of direct `.rs` files, with subdirectories separate. Include relevant tests and downstream workspace consumers; use `cargo test -p <crate>` and `make test` for acceptance (fuzz: `cargo test --manifest-path fuzz/Cargo.toml`).
- Linter: `src` direct files plus root/tests; `facts` direct a-f, g-m, n-z; each of `facts/{command_options,tests,word_spans,words}`; `rules/correctness` direct a-f, g-m, n-s, t-z; `rules/style` direct a-m and n-z; `rules/style/unquoted_expansion`; `rules/{portability,performance,security,common}` plus direct `rules` files; `ambient_contracts` and `suppression`.
- Semantic: `src` direct a-f, g-m, n-z; `builder`, `cfg`, `dataflow`, `plugins`, `source_closure`, and crate tests.
- Parser: `src` direct plus `parser` direct; `parser/{commands,lexer,tests,word,words}`; examples and crate tests with the relevant subsystem.
- Formatter: `src` direct plus `facts` and `visit`; `command` and `render_plan`; `streaming`; `word`; crate tests with the relevant subsystem.
- CLI: `src` direct plus `cli`; `commands` direct; `commands/check`; `shellcheck_compat` and `shellcheck_runtime`; integration tests split by test file.
- Small crates: `shuck-ast` + `shuck-indexer`; `shuck-config` + `shuck-discover` + `shuck-cache`; `shuck-run` + `shuck-benchmark` + `fuzz` (fuzz uses its own manifest).

## Hard invariants

- Lint rules read facts from `crates/shuck-linter/src/facts/`; rule files do not walk the AST or call traversal helpers. See [linter layering](crates/shuck-linter/AGENTS.md).
- `crates/shuck-linter/rules/*.yaml` is build and parity input. Rule changes update the matching spec.
- Rule codes use a category letter plus number; `SH-NNN` is a legacy suppression alias only.
- Config files are `.shuck.toml` or `shuck.toml` at the project root.
- The parser warns on `clippy::unwrap_used` outside tests (`crates/shuck-parser/src/parser/mod.rs`).
- Commits follow Conventional Commits; PRs are squash-merged, so the PR title is the commit.

## Where things are

| Topic | Doc |
| --- | --- |
| Crates, check pipeline, parser, indexer, semantic model | [architecture](docs/architecture.md) |
| Rules, dispatch, facts, diagnostics, suppressions, expansion analysis | [linting](docs/linting.md) |
| Ambient contracts and `# shuck: source=` directives | [contracts](docs/contracts.md) |
| Formatter design and options | [formatting](docs/formatting.md) |
| `shuck run`, `install`, and `shell` | [managed shells](docs/run.md) |
| Benchmarks, fixtures, profiling | [benchmarks](docs/benchmarks.md) |
| Clean room, toolchain, tests, large corpus, releases, commits | [development](docs/development.md) |
| Rust API compatibility boundary | [Rust API](docs/rust-api-compatibility.md) |
| Rule metadata | `crates/shuck-linter/rules/` |
| Reviewed S001 divergences | [S001 bugs](docs/S001_BUGS.md) |
| Linter crate layering rules | [shuck-linter AGENTS](crates/shuck-linter/AGENTS.md) |
