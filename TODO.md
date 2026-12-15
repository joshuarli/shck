Prefix: SHCK
Next: 14

# Open work
### SHCK-1 · P3 · config files silently ignore unknown keys that --config rejects

- **Area:** diagnose · config
- **Where:** crates/shuck-config/src/lib.rs:105 (`ShuckConfig`), :127 (`FormatConfig`), :243 (`LintConfig`), :1794 (`load_config_file`), and :1800 (`parse_config_override`)
- **Problem:** Project config deserialization silently ignores unknown root, format, and lint keys, while inline `--config` validates them. For a script that reports C006 by default, `select = ["C001"]` under `[lint]` suppresses C006. A typo such as `selects = ["C001"]` silently restores the default selection. An unknown table such as `[bogus]` also goes unnoticed. Several nested option structs already reject unknown keys.
- **Recommendation:** Add `deny_unknown_fields` to the root and section structs or emit a warning that names the ignored key. Cover a mistyped `[lint]` key in a project file.
- **Fix with:** refactor-rust
- **Effort:** S

### SHCK-2 · P3 · zsh leftovers advertise shells and config keys the code rejects or ignores

- **Area:** diagnose · config and help text
- **Where:** crates/shuck-cli/src/cli/run.rs:15, install.rs:21, shell.rs:12, and types.rs:171 (managed-shell help and parsing). crates/shuck-config/src/lib.rs:1321 and :1414 (config metadata). crates/shuck-run/src/types.rs:404 (runtime config validation).
- **Problem:** Help for `run`, `install`, and `shell` still lists zsh. The managed-shell argument parser rejects `--shell zsh`. The settings reference generator still advertises `[lint.zsh.plugins]` and `zsh` under `[run.shells]`. `shuck check` ignores the former and loads the latter without validating managed shell names. `shuck run` rejects the unsupported shell key during runtime config validation.
- **Recommendation:** Remove zsh from the three help strings and from configuration_metadata, or restore it end to end; validate [run] the same way in check and run; add a test that asserts --shell zsh is rejected.
- **Fix with:** refactor-rust
- **Effort:** S

### SHCK-4 · P3 · Bench driver has no regression verdict

- **Area:** bench
- **Where:** benches/driver.py (run); docs/benchmarks.md
- **Problem:** `make bench` runs tiers and workloads but has no accepted baseline, interleaved comparison or budget, so neither an immediate nor a cumulative slowdown fails it. The existing `bench-save`/`bench-compare` targets are separate and untiered.
- **Recommendation:** Have `make bench-check` compare a candidate against a saved rustybench baseline for the selected tier, interleaved, with a per-workload budget, and fail on an exceeded budget.
- **Fix with:** bench-pyramid
- **Effort:** M

### SHCK-5 · P3 · Parser benchmark and corpus script do not check their results

- **Area:** bench
- **Where:** crates/shuck-benchmark/benches/parser.rs:9 and :19. scripts/benchmarks/run_repo_corpus.sh:246-255.
- **Problem:** The parser benchmark consumes a top-level statement count without asserting the expected value. The repository-corpus script discards both output streams and uses Hyperfine's `--ignore-failure`. A change that does less work or fails to complete can look faster.
- **Recommendation:** Validate the expected statement count and corpus results once before timing. Distinguish expected lint findings from execution failures in the corpus script and reject failures or unexpected changes in results.
- **Fix with:** bench-pyramid
- **Effort:** S

### SHCK-6 · P3 · Tiered benchmarks omit process startup, whole-repo runs and memory

- **Area:** bench
- **Where:** benches/driver.py:46-56, docs/benchmarks.md:99-107, and scripts/benchmarks/run_repo_corpus.sh:249. The parser and linter memory scripts report `peak_live_bytes`.
- **Problem:** The tiered workloads time in-process paths. Process startup and whole-repository `shuck check` run through separate macro scripts. The standalone memory harnesses report live allocation peaks for library workloads, leaving CLI peak RSS unmeasured by the tier driver.
- **Recommendation:** Add a Scenario workload that runs the release `shuck check` binary over a fixture tree and records elapsed time and peak RSS for the invocation.
- **Fix with:** bench-pyramid
- **Effort:** M

### SHCK-7 · P3 · Benchmark runs do not identify fixture content or revision

- **Area:** bench
- **Where:** benches/driver.py:59 (preflight) and :129 (summary). crates/shuck-benchmark/resources/manifest.json (fixture metadata).
- **Problem:** The fixture manifest pins upstream revisions and byte sizes. Preflight checks the vendored files' sizes, so a same-size content change passes. Run summaries omit the tested shck revision and dirty state, which makes performance changes harder to attribute.
- **Recommendation:** Add content digests for the vendored files to the manifest and verify them in preflight. Record the tested revision and dirty state in every run summary.
- **Fix with:** bench-pyramid
- **Effort:** S

### SHCK-8 · P3 · Profiling commands need an undefined cargo profile

- **Area:** bench
- **Where:** docs/benchmarks.md:56; Cargo.toml
- **Problem:** The documented profiling commands use `--profile profiling`, which the workspace does not define, so they fail and regressions are harder to attribute.
- **Recommendation:** Define a `profiling` profile (release with debug symbols) in Cargo.toml, or fix the documented commands.
- **Fix with:** bench-pyramid
- **Effort:** S

### SHCK-9 · P3 · X047 requires a loop target the parser never produces

- **Area:** tests
- **Where:** crates/shuck-parser/src/parser/commands/loops.rs:93. crates/shuck-linter/src/rules/portability/multi_var_for_loop.rs:26, crates/shuck-linter/src/rules/parity_tests.rs:20, crates/shuck-linter/src/lib.rs:284, and crates/shuck-linter/resources/test/fixtures/portability/X047.sh.
- **Problem:** X047 reports the second target of a `for` loop. Since zsh support was dropped, the parser creates at most one target, so the source fixture cannot produce X047 and parity allowlists its empty snapshot. `AnalysisRequest::from_file` also accepts caller-supplied ASTs.
- **Recommendation:** Check whether callers rely on X047 for caller-built multi-target ASTs. If that behavior is supported, add a positive AST-level test and document why the source fixture is silent. Otherwise, retire the unreachable rule and its fixture together.
- **Fix with:** none
- **Effort:** S

### SHCK-11 · P3 · Review remaining zsh semantic surfaces and dormant paths

- **Area:** semantic · zsh
- **Where:** crates/shuck-semantic/src/lib.rs:521 and :888. crates/shuck-semantic/src/source_closure/plugin_managers/mod.rs:35 and :45. crates/shuck-semantic/src/source_closure/mod.rs:1565. crates/shuck-linter/src/lib.rs:352.
- **Problem:** `PluginResolver` remains public and the linter exposes it through `AnalysisRequest`. The source-closure plugin request and deferred-read helpers return empty results, and a constant-false guard disables the resolver fallback for source paths. `shell_behavior_at` now returns only the shell dialect. The remaining adapter files and public APIs need a reachability and consumer review before removal.
- **Recommendation:** Trace consumers and reachable behavior, decide which surfaces remain supported, and remove only paths proven unused with appropriate API and behavior coverage.
- **Fix with:** dead-code-archaeology
- **Effort:** M

### SHCK-12 · P3 · Cover extended selector specificity against ignored rules

- **Area:** tests · rule selection
- **Where:** crates/shuck-linter/src/rule_selector.rs:81 and crates/shuck-linter/tests/public_api.rs:93.
- **Problem:** The two test layers supply the exact-rule specificity through `select = ["C006"]` and `ignore = ["S074"]`, respectively. Both would still pass if the implementation omitted `extend-select` when collecting specificity levels.
- **Recommendation:** Add a layer where `extend-select` alone supplies an exact selector, for example `select = ["ALL"]`, `extend-select = ["C006"]`, and `ignore = ["C"]`. Assert that C006 remains enabled and another C rule is disabled.
- **Fix with:** none
- **Effort:** S

### SHCK-13 · P3 · Version subcommand and terminal footer coverage are missing

- **Area:** Owned-tool CLI
- **Where:** crates/shuck-cli/src/cli/mod.rs:58, crates/shuck-cli/src/lib.rs:114, crates/shuck-cli/src/shellcheck_compat/render.rs:59, and crates/shuck-cli/tests/help_contract.rs:129 and :157. https://github.com/joshuarli/usr/blob/d90ae42ca55055ff4a665b861168ac77ee87feb9/dotfiles/base/.agents/standards/design-cli.md#owned-tools
- **Problem:** PR #49 added the footer to terminal `--version` output in both native and ShellCheck compatibility modes. The required `version` subcommand is still missing, and the integration tests capture stdout without exercising the terminal-only footer.
- **Recommendation:** Add the `version` subcommand and share the existing version output and terminal footer with `--version`. Assert the exact footer appears once on a PTY and preserve redirected and structured version formats, existing aliases, and other meanings of `-v`.
- **Fix with:** none
- **Effort:** S

### SHCK-10 · P4 · C098 spec rationale contradicts its safe fix

- **Area:** diagnose · rule metadata
- **Where:** crates/shuck-linter/rules/C098.yaml:14-16 (`rationale` and `fix_description`). crates/shuck-linter/src/rules/correctness/set_flags_without_dashes.rs:45.
- **Problem:** The rule rationale tells the reader to 'Add a dash before the flags: set -euo pipefail', but the safe fix inserts '--' instead: 'set euox pipefail' becomes 'set -- euox pipefail', which keeps the words as positional parameters and never enables the options. The fixed script therefore still does not have the behavior the rationale names.
- **Recommendation:** Reword the rationale to match the existing `fix_description`, which says the fix makes the bare operands explicit positional parameters. Keep the diagnostic about possible missing option prefixes.
- **Fix with:** refactor-rust
- **Effort:** S
