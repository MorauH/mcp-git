//! `git show` — show a commit or object.

use super::run_git;

/// Run `git show` for a given revision.
///
/// Shows the diff introduced by a commit along with its metadata.
pub fn git_show(repo_path: &str, revision: &str, stat_only: bool) -> Result<String, String> {
    crate::safety::validate_ref_name(revision)
        .is_safe
        .then_some(())
        .ok_or_else(|| format!("Invalid revision: {}", revision))?;

    let mut args: Vec<&str> = vec!["show"];

    if stat_only {
        args.push("--stat");
    }

    args.push(revision);

    run_git(repo_path, &args)
}
