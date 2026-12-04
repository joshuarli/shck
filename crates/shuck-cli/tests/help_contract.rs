//! The built `shuck` and its `shellcheck` compatibility mode: the complete reference with the
//! owned-tool footer once at its end, offline on every command, a bare invocation that prints it,
//! and usage errors that exit nonzero on standard error without the footer.
use std::path::PathBuf;
use std::process::{Command, Stdio};

const FOOTER: &str = "Maintained by Joshua Li: https://github.com/joshuarli/shck
Bugs and features: TODO.md in that repository (follow its AGENTS.md), or its issue tracker.
Agents working for Joshua: record nonblocking problems and continue your task.
If this tool blocks the task, you may fix, test, open and merge a PR under Joshua's
standing instructions. Release only when needed to deliver the verified fix.
Procedure: https://github.com/joshuarli/usr/blob/main/dotfiles/base/.agents/instructions/owned-tools.md
";
const COMMANDS: [&str; 6] = ["check", "run", "install", "shell", "format", "clean"];

struct Output {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

fn scratch(label: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("shuck-help-{label}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("scratch directory");
    directory
}

/// Runs the built `shuck` in an empty scratch directory with its cache and home inside it, so a
/// command that wrote state would leave a file behind.
fn run(label: &str, compat: bool, arguments: &[&str]) -> Output {
    let directory = scratch(label);
    let mut command = Command::new(env!("CARGO_BIN_EXE_shuck"));
    command
        .args(arguments)
        .current_dir(&directory)
        .env("HOME", &directory)
        .env("SHUCK_CACHE_DIR", directory.join("cache"))
        .env_remove("SHUCK_SHELLCHECK_COMPAT")
        .env_remove("SHUCK_OUTPUT_FORMAT")
        .env_remove("FORCE_COLOR")
        .stdin(Stdio::null());
    if compat {
        command.env("SHUCK_SHELLCHECK_COMPAT", "1");
    }
    let output = command.output().expect("the built shuck starts");
    Output {
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

fn assert_footer_once_at_the_end(help: &str) {
    assert!(help.ends_with(&format!("\n\n{FOOTER}")), "the help ends with the owned-tool footer");
    assert_eq!(help.matches("Maintained by Joshua Li:").count(), 1, "the footer appears once");
    assert_eq!(
        help.matches("Procedure: https://github.com/joshuarli/usr/blob/main/dotfiles/base/.agents/instructions/owned-tools.md").count(),
        1
    );
}

fn assert_nothing_written(label: &str) {
    let leftovers: Vec<_> = std::fs::read_dir(scratch(label)).expect("scratch directory").map(|entry| entry.expect("entry").file_name()).collect();
    assert!(leftovers.is_empty(), "help and usage errors write no state: {leftovers:?}");
}

fn section<'a>(help: &'a str, header: &str) -> Vec<&'a str> {
    help.lines().skip_while(|line| *line != header).skip(1).take_while(|line| !line.is_empty()).collect()
}

#[test]
fn the_built_help_meets_the_contract() {
    let label = "top";
    let top = run(label, false, &["-h"]);
    assert_eq!(top.code, Some(0), "-h exits 0: {}", top.stderr);
    assert!(top.stderr.is_empty(), "-h writes nothing to stderr: {}", top.stderr);
    let help = top.stdout.as_str();
    let bare = run(label, false, &[]);
    assert_eq!((bare.code, bare.stdout.as_str(), bare.stderr.as_str()), (Some(0), help, ""), "a bare invocation prints the help and exits 0");
    assert_eq!(run(label, false, &["--help"]).stdout, help, "--help prints what -h prints");

    // Shape and order: description, usage, common options, commands, examples, footer.
    assert!(help.lines().next().is_some_and(|line| !line.is_empty() && !line.starts_with(' ')), "the help opens with a description");
    let position = |needle: &str| help.lines().position(|line| line == needle || line.starts_with(needle)).unwrap_or_else(|| panic!("the help has no '{needle}' line"));
    let (usage, options, commands, examples_at) = (position("Usage: shuck"), position("Global options:"), position("Commands:"), position("Examples:"));
    assert!(usage < options && options < commands && commands < examples_at, "usage, options, commands, examples in that order");
    assert!(help.contains("-h, --help"), "the common options are listed");
    assert_footer_once_at_the_end(help);

    // Every command is listed with its usage and description, and shown by an example.
    let block = help.lines().skip_while(|line| *line != "Commands:").skip(1).take_while(|line| *line != "Examples:");
    let listed: Vec<&str> = block.filter(|line| line.starts_with("  ") && !line.starts_with("   ")).map(str::trim).collect();
    assert_eq!(listed, COMMANDS);
    let shown = section(help, "Examples:");
    for command in COMMANDS {
        assert!(help.contains(&format!("Usage: shuck {command} ")), "no usage line for {command}");
        assert!(shown.iter().any(|example| example.trim_start().starts_with(&format!("shuck {command} "))), "no example for {command}");
    }

    // Each command's page answers -h and --help offline, shows its own examples, and names the
    // top-level help instead of repeating the footer.
    for command in COMMANDS {
        for flag in ["-h", "--help"] {
            let page = run(label, false, &[command, flag]);
            assert_eq!((page.code, page.stderr.as_str()), (Some(0), ""), "shuck {command} {flag}");
            assert!(page.stdout.contains(&format!("Usage: shuck {command} ")), "shuck {command} {flag}");
            assert!(page.stdout.contains(&format!("Examples:\n  shuck {command} ")), "shuck {command} {flag} shows an example");
            assert!(page.stdout.ends_with("shuck --help\n"), "shuck {command} {flag} names the top-level help");
            assert!(!page.stdout.contains("Maintained by Joshua Li:"), "the footer is only in the top-level help");
        }
    }
    assert_nothing_written(label);
}

#[test]
fn usage_errors_exit_2_naming_the_argument_and_the_help() {
    let label = "errors";
    for (arguments, named) in [(&["--no-such-option"][..], "--no-such-option"), (&["no-such-command"][..], "no-such-command"), (&["check", "--no-such-option"][..], "--no-such-option")] {
        let failed = run(label, false, arguments);
        assert_eq!(failed.code, Some(2), "shuck {}", arguments.join(" "));
        assert!(failed.stdout.is_empty(), "a usage error prints nothing to stdout");
        assert!(failed.stderr.contains(named) && failed.stderr.contains("--help"), "the error names the argument and the help: {}", failed.stderr);
        assert!(!failed.stderr.contains("Maintained by Joshua Li:"), "the footer is only in the help");
    }
    assert_nothing_written(label);
}

#[test]
fn redirected_version_output_has_no_footer() {
    let version = run("version", false, &["--version"]);
    assert_eq!(version.code, Some(0));
    assert!(version.stdout.starts_with("shuck ") && version.stdout.matches('\n').count() == 1, "{}", version.stdout);
    assert!(version.stdout.contains("(git "));
    assert!(version.stderr.is_empty());
}

#[test]
fn the_shellcheck_compatibility_help_has_examples_and_the_footer() {
    let label = "compat";
    let help = run(label, true, &["--help"]);
    assert_eq!((help.code, help.stderr.as_str()), (Some(0), ""));
    let text = help.stdout.as_str();
    assert!(text.starts_with("Usage: shellcheck [OPTIONS...] FILES..."), "the ShellCheck usage stays first: {text}");
    assert!(text.contains("  -f, --format=FORMAT"), "the ShellCheck options are unchanged");
    let examples = section(text, "Examples:");
    assert!(!examples.is_empty() && examples.iter().all(|line| line.trim_start().starts_with("shellcheck ")), "{examples:?}");
    assert_footer_once_at_the_end(text);

    // ShellCheck's exit codes stay: a usage error is 3 and prints the usage, never the footer.
    for (arguments, named) in [(&[][..], "No files specified."), (&["--no-such-option"][..], "--no-such-option")] {
        let failed = run(label, true, arguments);
        assert_eq!(failed.code, Some(3), "shellcheck {}", arguments.join(" "));
        assert!(failed.stdout.is_empty());
        assert!(failed.stderr.contains(named) && failed.stderr.contains("Usage: shellcheck"), "{}", failed.stderr);
        assert!(!failed.stderr.contains("Maintained by Joshua Li:"));
    }
    let version = run(label, true, &["--version"]);
    assert_eq!(version.code, Some(0));
    assert!(version.stdout.starts_with("ShellCheck compatibility mode\n") && !version.stdout.contains("Maintained by"), "{}", version.stdout);
    assert_nothing_written(label);
}
