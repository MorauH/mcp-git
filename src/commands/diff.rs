//! `git diff` — show changes between commits, working tree, etc.

use super::run_git;

/// Run `git diff` with the given arguments.
///
/// Supports comparing staged vs unstaged, specific commits, and file paths.
pub fn git_diff(
    repo_path: &str,
    target: Option<&str>,
    staged: bool,
    paths: &[String],
) -> Result<String, String> {
    let mut args: Vec<&str> = vec!["diff"];

    if staged {
        args.push("--cached");
    }

    if let Some(t) = target {
        crate::safety::validate_ref_name(t)
            .is_safe
            .then_some(())
            .ok_or_else(|| format!("Invalid ref: {}", t))?;
        args.push(t);
    }

    // Separator before paths
    if !paths.is_empty() {
        args.push("--");
        for p in paths {
            args.push(p.as_str());
        }
    }

    run_git(repo_path, &args)
}
