//! The gate for `xpui-backends`.
//!
//! Everything CI checks, in one command, and **only what this repository has
//! to check**. It holds the FreeInkUI shim, so it carries the
//! C++ stages that seven of the ten do not: the shim's own formatting, its
//! header against its definitions, the documented snippets, and a syntax-only
//! compile.
//!
//! ```text
//! ./build-and-test.sh          check everything
//! ./build-and-test.sh fix      format in place first
//! ```
//!
//! Each repository in the organisation has its own copy of this shape, holding
//! its own list. **This file is the part that is meant to differ**; the modules
//! under it are byte-identical, and `shared_files_agree` in `xpui-dev` hashes
//! all thirteen across the nine, so a fix to the fence scanner cannot land in one
//! repository and not the rest.
//!
//! A check written and never listed below is a dead function, which clippy
//! fails the build over.

mod agents;
mod cargo;
mod commands;
mod comments;
mod cpp;
mod docs;
mod faults;
mod fences;
mod pages;
mod paths;
mod prose;
mod readme;
mod reference;
mod rustdoc;
mod shim;
mod tree;

use std::process::ExitCode;

/// Files under a `src/` may not exceed this. A ratchet, not a law of nature:
/// raising it is a decision to argue for in a commit message, never a way to
/// land a file.
const LINE_LIMIT: usize = 400;

/// Crates with no tests, and why. The reason prints on every run so it is
/// re-read rather than accumulated — and an exemption for a crate that has
/// since grown tests fails, rather than sitting there as a comment nobody
/// removes.
const UNTESTED: [(&str, &str); 0] = [];

/// Fence languages this repository's prose is written in.
///
/// The list exists so that ` ```rustt ` is an error rather than a shrug: an
/// unknown language silently compiles nothing, and a typo is the likeliest
/// way for a Rust block to stop being checked.
const KNOWN_LANGUAGES: [&str; 19] = [
    "text", "bash", "sh", "shell", "console", "cpp", "c", "toml", "yaml", "yml", "json", "ini",
    "diff", "ascii", "mermaid", "markdown", "md", "python", "cmake",
];

/// Documents whose ```rust is illustrative rather than compilable.
const NOT_COMPILED: [&str; 0] = [];

/// Pages that are not a repository's front door.
const NOT_A_FRONT_PAGE: [&str; 1] = ["docs/README.md"];

/// The root README's headings, in order.
const README_ORDER: &[&str] = &[
    "Which crate you want",
    "Using it",
    "Requirements",
    "Checking it",
    "Where it sits",
    "License",
];
const README_OPTIONAL: &[&str] = &["Which crate you want", "Requirements"];
const NESTED_ORDER: &[&str] = &[
    "Using it",
    "Requirements",
    "Checking it",
    "Where next",
    "License",
];
const NESTED_OPTIONAL: &[&str] = &["Requirements", "Where next"];

/// `AGENTS.md` exists and `CLAUDE.md` is a symlink to it.
const AGENTS_FILE: bool = true;

/// Every publishable crate denies `missing_docs`.
const DOCUMENTED: bool = true;

/// How long a comment may be. `None` is not adopted.
const COMMENT_CAPS: Option<comments::Caps> = Some(comments::Caps {
    doc: 15,
    header: 15,
    run: 10,
});
/// No comment is about the past.
const NARRATION_CHECKED: bool = true;
/// Which files the two comment checks read. `None` is every tracked source,
/// manifest and C++ file outside `tests/`.
const COMMENT_SCOPE: Option<&str> = None;

/// Where the reference pages are, and how far they mirror rustdoc. `None` is
/// not adopted.
///
/// The pattern takes each crate's index and its category pages alike.
/// `xpui_abi_check` is not listed: it is tooling for this gate, and `AGENTS.md`
/// says why.
const REFERENCE: Option<reference::Reference> = Some(reference::Reference {
    crates: &["xpui_dessen", "xpui_eg", "xpui_fui", "xpui_screenshot"],
    pages: "*/docs/reference*.md",
    complete: true,
    exempt: &[],
});

/// Bare-metal targets the backends are linted for, whether each is required,
/// and which backends each compiles. `xpui-dessen` runs only on the dessen VM,
/// linted for both of its targets: `riscv32im`, what an app builds for and
/// every VM runs, and `riscv32imc`, which a VM built with `DVM_RVC=1` runs.
const BARE_METAL: [(&str, bool, &[&str]); 4] = [
    ("riscv32imc-unknown-none-elf", true, &LINT_CRATES),
    ("thumbv6m-none-eabi", false, &LINT_CRATES),
    ("riscv32imc-unknown-none-elf", true, &DESSEN),
    ("riscv32im-unknown-none-elf", true, &DESSEN),
];

/// The dessen backend, alone: the only one that runs on the dessen VM.
const DESSEN: [&str; 2] = ["-p", "xpui-dessen"];

/// What the first two bare-metal runs compile. `xpui-screenshot` is host-only
/// and `xpui-abi-check` is a build-time tool, so neither belongs here.
const LINT_CRATES: [&str; 4] = ["-p", "xpui-embedded-graphics", "-p", "xpui-fui"];

/// The features the host tests need: the FreeInkUI backend's doubles, so a host
/// test binary links without a C++ toolchain, and the dessen backend's reports
/// for tests (`inspect`), so its tests of them run.
const TEST_FEATURES: &str = "--features=xpui-fui/testing,xpui-dessen/inspect";

fn main() -> ExitCode {
    // Every path in every check is relative to the repository root, so the
    // gate answers the same from anywhere it is invoked.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask/..");
    std::env::set_current_dir(root).expect("the repository root");

    // A typo is not a check: a gate that silently treats `fx` as `check`
    // reports a pass for a run nobody asked for.
    let fix = match std::env::args().nth(1).as_deref() {
        None | Some("check") => false,
        Some("fix") => true,
        Some(other) => {
            eprintln!("unknown argument `{other}`\nusage: ./build-and-test.sh [check|fix]");
            return ExitCode::from(2);
        }
    };
    let mut failed = 0;

    let mut gate: Vec<(&str, Box<dyn Fn() -> Result<String, String>>)> = vec![
        (
            "format",
            Box::new(move || {
                if fix {
                    cargo::cargo(&["fmt", "--all"])
                } else {
                    cargo::cargo(&["fmt", "--all", "--check"])
                }
            }),
        ),
        ("file sizes", Box::new(|| tree::file_sizes(LINE_LIMIT))),
        (
            "crates are tested",
            Box::new(|| tree::crates_are_tested(&UNTESTED)),
        ),
        ("READMEs warn", Box::new(tree::readmes_warn)),
        (
            "prose is compiled",
            Box::new(|| prose::is_compiled(&NOT_COMPILED, &KNOWN_LANGUAGES)),
        ),
        ("documented paths resolve", Box::new(docs::doc_paths)),
        (
            "rustdoc links resolve",
            Box::new(|| cargo::rustdoc(&["--workspace", TEST_FEATURES])),
        ),
        (
            "the reference mirrors rustdoc",
            Box::new(|| reference::mirrors_rustdoc(REFERENCE.as_ref())),
        ),
        (
            "documented commands resolve",
            Box::new(|| commands::resolve(&cargo::packages(), &[])),
        ),
        (
            "the header's symbols are all defined",
            Box::new(shim::symbols_agree),
        ),
        (
            "documented C++ compiles",
            Box::new(|| cpp::snippets_compile(shim::snippet_includes(), true)),
        ),
        ("lint", Box::new(lint)),
        ("tests", Box::new(tests)),
        (
            "doctests",
            Box::new(|| cargo::cargo(&["test", "--workspace", TEST_FEATURES, "--doc"])),
        ),
        ("the shim compiles", Box::new(shim::shim_compiles)),
        ("the shim draws what it says", Box::new(shim::shim_checks)),
        (
            "README sections",
            Box::new(|| {
                readme::readme_sections(
                    README_ORDER,
                    README_OPTIONAL,
                    NESTED_ORDER,
                    NESTED_OPTIONAL,
                    &NOT_A_FRONT_PAGE,
                )
            }),
        ),
        (
            "AGENTS.md",
            Box::new(|| agents::agents_file_exists(AGENTS_FILE)),
        ),
        (
            "published crates deny missing_docs",
            Box::new(|| tree::published_crates_deny_missing_docs(DOCUMENTED)),
        ),
        (
            "comment blocks",
            Box::new(|| comments::comment_blocks(COMMENT_CAPS, COMMENT_SCOPE)),
        ),
        (
            "comment narration",
            Box::new(|| comments::comment_narration(NARRATION_CHECKED, COMMENT_SCOPE)),
        ),
    ];

    // C++ formatting sits beside the Rust formatting, and is the same
    // decision: this shim is the half a firmware author reads, so it is held
    // to the standard of the firmware it plugs into.
    gate.insert(1, ("C++ format", Box::new(move || cpp::format(fix))));

    // Last, after every insert and extend, owning the names: a closure in
    // the vector cannot borrow the vector.
    let names: Vec<String> = gate.iter().map(|(n, _)| n.to_string()).collect();
    gate.push((
        "the gate is documented",
        Box::new(move || agents::agents_documents_the_gate(&names)),
    ));

    for (name, check) in gate.drain(..) {
        println!("\n==> {name}");
        match check() {
            Ok(note) if note.is_empty() => println!("    ok"),
            Ok(note) => println!("    {}", note.replace('\n', "\n    ")),
            Err(why) => {
                println!("{why}");
                eprintln!("FAILED: {name}");
                failed += 1;
            }
        }
    }

    if failed == 0 {
        println!("\nChecks passed.");
        ExitCode::SUCCESS
    } else {
        eprintln!("\n{failed} check(s) failed.");
        ExitCode::FAILURE
    }
}

/// Clippy: the host, both bare-metal targets, and `xpui-screenshot` without
/// its optional half.
///
/// That last run is not redundant. `--workspace` unifies features, so a crate
/// anything opts into is always compiled with that feature on — and
/// `xpui-screenshot` without `golden` is exactly what `xpui-simulator`
/// consumes and what nothing above ever builds. A helper left ungated beside
/// its gated caller is dead code there, and `-D warnings` makes that a hard
/// failure for the consumer and not for us.
fn lint() -> Result<String, String> {
    cargo::cargo(&[
        "clippy",
        "--workspace",
        "--all-targets",
        TEST_FEATURES,
        "--",
        "-D",
        "warnings",
    ])?;
    let mut notes = vec!["host".to_string()];
    bare_metal(&mut notes)?;
    cargo::cargo(&[
        "clippy",
        "-p",
        "xpui-screenshot",
        "--no-default-features",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ])?;
    notes.push("xpui-screenshot without golden".into());
    Ok(notes.join(", "))
}

/// The workspace, plus the two configurations `--workspace` cannot reach.
fn tests() -> Result<String, String> {
    cargo::cargo(&["test", "--workspace", TEST_FEATURES])?;
    // `embedded_graphics` has one test that exists only behind a feature,
    // because what it proves exists only behind that feature: that `Backend`
    // is genuinely `Sync` rather than claiming to be. Without this line
    // `tests/sync.rs` compiles to nothing and never executes.
    cargo::cargo(&[
        "test",
        "-p",
        "xpui-embedded-graphics",
        "--features",
        "critical-section",
    ])?;
    // `--all-targets` does not include doctests, and the feature-off shape
    // is what `xpui-simulator` consumes.
    cargo::cargo(&[
        "test",
        "-p",
        "xpui-screenshot",
        "--no-default-features",
        "--doc",
    ])?;
    Ok("workspace, critical-section, screenshot without golden".into())
}
/// Clippy on each bare-metal target, with warnings as errors.
///
/// The host build never parses code behind `cfg(target_os = "none")` — no
/// allocator, no panic handler — so these are the only gates that reach it
/// before a firmware build does. None of these targets has atomic compare-and-swap:
/// load and store only, never `swap`, `fetch_or` or `compare_exchange`.
/// `thumbv6m` is a second architecture rather than a stricter one.
fn bare_metal(notes: &mut Vec<String>) -> Result<(), String> {
    {
        for (triple, required, crates) in BARE_METAL {
            {
                if !cargo::target_installed(triple) {
                    {
                        if required {
                            {
                                return Err(format!(
                                    "{triple} is not installed, and it is the only gate that reaches\n\
                     this repository's no_std paths. `rustup target add {triple}`"
                                ));
                            }
                        }
                        notes.push(format!("{triple} SKIPPED — rustup target add {triple}"));
                        continue;
                    }
                }
                let mut arguments = vec!["clippy", "--release"];
                arguments.extend_from_slice(crates);
                arguments.extend_from_slice(&["--target", triple, "--", "-D", "warnings"]);
                cargo::cargo(&arguments)?;
                notes.push(if crates == DESSEN {
                    format!("xpui-dessen for {triple}")
                } else {
                    triple.to_string()
                });
                // Every dessen app links its host (`--cfg xpui_static_host`),
                // a path no other build compiles: lint it as the apps build it,
                // in a target directory of its own so the two do not keep
                // invalidating each other.
                if crates == DESSEN {
                    let mut linked =
                        vec!["clippy", "--release", "--target-dir", "target/static-host"];
                    linked.extend_from_slice(crates);
                    linked.extend_from_slice(&["--target", triple, "--", "-D", "warnings"]);
                    cargo::cargo_with_rustflags("--cfg xpui_static_host", &linked)?;
                    notes.push(format!("xpui-dessen for {triple}, as an app links it"));
                }
            }
        }
        Ok(())
    }
}
