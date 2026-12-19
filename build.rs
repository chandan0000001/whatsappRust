//! Compiles translations and embeds the icon and version information in
//! Windows executables.

use std::path::{Path, PathBuf};

/// The output of `git <args>` in the package root, trimmed, when git and
/// the ref are available. Packaging builds without a checkout embed no
/// revision and fall back to the documented fork base in `identity.rs`.
fn git_output(root: &Path, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!text.is_empty()).then_some(text)
}

fn git_path(root: &Path, rel: &str) -> Option<PathBuf> {
    let raw = git_output(root, &["rev-parse", "--git-path", rel])?;
    let path = PathBuf::from(raw);
    Some(if path.is_absolute() {
        path
    } else {
        root.join(path)
    })
}

fn emit_git_ref_watch(root: &Path, rel: &str) {
    let Some(mut path) = git_path(root, rel) else {
        return;
    };
    if path.exists() {
        println!("cargo:rerun-if-changed={}", path.display());
        return;
    }
    // A ref that lives only in `packed-refs` or belongs to an added remote
    // has no loose file yet; watch its nearest existing git ancestor dir so
    // creating or fetching it invalidates the cached revision.
    while let Some(parent) = path.parent() {
        if parent.exists() {
            println!("cargo:rerun-if-changed={}", parent.display());
            break;
        }
        path = parent.to_path_buf();
    }
}

fn emit_git_rerun_hints(root: &Path) {
    // Re-run whenever HEAD moves, branches commit, refs pack, or worktrees switch.
    for rel in ["HEAD", "packed-refs", "refs/remotes/upstream/main"] {
        emit_git_ref_watch(root, rel);
    }
    if let Some(sym_ref) = git_output(root, &["symbolic-ref", "-q", "HEAD"]) {
        emit_git_ref_watch(root, &sym_ref);
    }
}

fn env_override(name: &str) -> Option<String> {
    println!("cargo:rerun-if-env-changed={name}");
    std::env::var_os(name)
        .map(|v| v.to_string_lossy().trim().to_owned())
        .filter(|v| !v.is_empty())
}

fn main() {
    fastframe_i18n::build::compile_catalogs("assets/i18n");

    let root = std::env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from);
    if let Some(root) = root.as_deref()
        && git_output(root, &["rev-parse", "--git-dir"]).is_some()
    {
        emit_git_rerun_hints(root);
    }

    // Embed the actual integrated upstream base (merge-base, never merely the
    // newest fetched upstream/main) and this build's fork revision. No network
    // is involved.
    if let Some(revision) = env_override("WHATSAPPRUST_UPSTREAM_REVISION").or_else(|| {
        let root = root.as_deref()?;
        git_output(root, &["merge-base", "HEAD", "refs/remotes/upstream/main"])
    }) {
        println!("cargo:rustc-env=WHATSAPPRUST_UPSTREAM_REVISION={revision}");
    }
    if let Some(revision) = env_override("WHATSAPPRUST_BUILD_REVISION")
        .or_else(|| git_output(root.as_deref()?, &["rev-parse", "HEAD"]))
    {
        println!("cargo:rustc-env=WHATSAPPRUST_BUILD_REVISION={revision}");
    }

    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=packaging/windows/whatsappRust.ico");
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("packaging/windows/whatsappRust.ico")
            .set("ProductName", "whatsappRust")
            .set("FileDescription", "whatsappRust");
        if let Err(error) = resource.compile() {
            println!("cargo:warning=Windows resources not embedded: {error}");
        }
    }
}
