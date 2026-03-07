//! `git add` — stage files for commit.

use super::run_git;

/// Run `git add` to stage specified files.
///
/// Validates paths to prevent staging sensitive files.
pub fn git_add(repo_path: &str, paths: &[String]) -> Result<String, String> {
    if paths.is_empty() {
        return Err("No paths specified for git add".into());
    }

    for p in paths {
        let check = crate::safety::validate_path(p);
        if !check.is_safe {
            return Err(check.reason.unwrap_or_default());
        }
    }

    let mut args: Vec<&str> = vec!["add", "--"];
    for p in paths {
        args.push(p.as_str());
    }

    run_git(repo_path, &args)?;
    Ok("Files staged successfully".into())
}
