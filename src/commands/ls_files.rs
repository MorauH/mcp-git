//! `git ls-files` — list tracked files.

use super::run_git;

/// Run `git ls-files` to list tracked files.
///
/// Optionally filters by a glob pattern.
pub fn git_ls_files(
    repo_path: &str,
    pattern: Option<&str>,
    others: bool,
    modified: bool,
) -> Result<String, String> {
    let mut args: Vec<&str> = vec!["ls-files"];

    if others {
        args.push("--others");
        args.push("--exclude-standard");
    }

    if modified {
        args.push("--modified");
    }

    if let Some(p) = pattern {
        args.push("--");
        args.push(p);
    }

    run_git(repo_path, &args)
}
