//! The FreeInkUI shim's own stages: its header against its definitions, where
//! a documented snippet's headers are, and a syntax-only compile.

use std::path::PathBuf;

use crate::cpp;

/// The boundary this repository owns: its own header against its own shim.
///
/// `fui/tests/abi.rs` compares *signatures*. This compares *presence*, which
/// that cannot read, and the two do not overlap. The other two pairs read a
/// C++ host and a firmware, and moved to `xpui-cpp` with them.
pub fn symbols_agree() -> Result<String, String> {
    let header = cpp::symbols("xpui_fui_", &[PathBuf::from("fui/cpp/xpui_fui.h")])?;
    if header.is_empty() {
        return Err("no xpui_fui_ symbols in fui/cpp/xpui_fui.h — nothing was compared".into());
    }
    let shim = cpp::symbols("xpui_fui_", &[PathBuf::from("fui/cpp/xpui_fui.cpp")])?;
    cpp::symbols_agree(
        "xpui_fui.h and xpui_fui.cpp",
        "header",
        &header,
        "shim",
        &shim,
    )
    .map_err(|why| {
        format!(
            "{why}\n\nA symbol in a header with no definition is a link error waiting\n\
                 for whoever includes it."
        )
    })?;
    Ok(format!("{} symbol(s)", header.len()))
}

/// Where a documented C++ snippet's headers are, or the reason there are none.
pub fn snippet_includes() -> Result<Vec<String>, String> {
    let sdk = cpp::freeink_include()
        .ok_or("FreeInkUI headers not found. Set FREEINK_SDK_INCLUDE to run it.")?;
    Ok(vec![
        format!("-I{}", sdk.display()),
        "-Ifui/cpp".to_string(),
    ])
}

/// The shim compiles, on its own terms.
///
/// `-fno-exceptions -fno-rtti` because it is compiled into a firmware that
/// builds with both off; a shim that needs either would link there and fail
/// nowhere else.
pub fn shim_compiles() -> Result<String, String> {
    let Some(sdk) = cpp::freeink_include() else {
        return cpp::skipped("FreeInkUI headers not found. Set FREEINK_SDK_INCLUDE.");
    };
    let status = std::process::Command::new("clang++")
        .args([
            "-std=c++17",
            "-fsyntax-only",
            "-fno-exceptions",
            "-fno-rtti",
            "-Wall",
            "-Wextra",
        ])
        .arg(format!("-I{}", sdk.display()))
        .args(["-Ifui/cpp", "fui/cpp/xpui_fui.cpp"])
        .status()
        .map_err(|e| format!("clang++: {e}"))?;
    if status.success() {
        Ok("clean".into())
    } else {
        Err("fui/cpp/xpui_fui.cpp does not compile".into())
    }
}

/// What the shim draws, pixel for pixel: `fui/cpp/tests/shim_checks.cpp`,
/// built with the shim and FreeInkUI's own source, and run.
pub fn shim_checks() -> Result<String, String> {
    let Some(sdk) = cpp::freeink_include() else {
        return cpp::skipped("FreeInkUI headers not found. Set FREEINK_SDK_INCLUDE.");
    };
    let source = sdk.join("../src/FreeInkUI.cpp");
    let binary = std::env::temp_dir().join(format!("xpui-shim-checks-{}", std::process::id()));
    let built = std::process::Command::new("clang++")
        .args([
            "-std=c++17",
            "-fno-exceptions",
            "-fno-rtti",
            "-Wall",
            "-Wextra",
        ])
        .arg(format!("-I{}", sdk.display()))
        .args([
            "-Ifui/cpp",
            "fui/cpp/tests/shim_checks.cpp",
            "fui/cpp/xpui_fui.cpp",
        ])
        .arg(&source)
        .arg("-o")
        .arg(&binary)
        .status()
        .map_err(|e| format!("clang++: {e}"))?;
    if !built.success() {
        return Err("fui/cpp/tests/shim_checks.cpp does not build".into());
    }
    let out = run_bounded(&binary, std::time::Duration::from_secs(60));
    let _ = std::fs::remove_file(&binary);
    let out = out?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).trim().to_string());
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    Err(if stderr.is_empty() {
        format!("the checks stopped: {}", out.status)
    } else {
        stderr
    })
}

/// Runs `binary`, killing it past `limit`: a check that loops forever fails
/// the gate instead of hanging it.
fn run_bounded(
    binary: &std::path::Path,
    limit: std::time::Duration,
) -> Result<std::process::Output, String> {
    use std::process::{Command, Stdio};
    let mut child = Command::new(binary)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{}: {e}", binary.display()))?;
    let start = std::time::Instant::now();
    while child.try_wait().map_err(|e| e.to_string())?.is_none() {
        if start.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!(
                "the checks ran past {} s, and were stopped",
                limit.as_secs()
            ));
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    child.wait_with_output().map_err(|e| e.to_string())
}
