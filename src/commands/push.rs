//! `git push` — push commits to a remote.
//!
//! Force-push is **never** allowed.

use super::run_git;

/// Run `git push` to the specified remote and branch.
///
/// Force-push (`--force`, `-f`, `--force-with-lease`) is blocked.
pub fn git_push(
    repo_path: &str,
    remote: Option<&str>,
    branch: Option<&str>,
) -> Result<String, String> {
    let mut args: Vec<&str> = vec!["push"];

    if let Some(r) = remote {
        crate::safety::validate_ref_name(r)
            .is_safe
            .then_some(())
            .ok_or_else(|| format!("Invalid remote name: {}", r))?;
        args.push(r);
    }

    if let Some(b) = branch {
        crate::safety::validate_ref_name(b)
            .is_safe
            .then_some(())
            .ok_or_else(|| format!("Invalid branch name: {}", b))?;
        args.push(b);
    }

    // Extra safety: validate push-specific blocked patterns
    let push_check = crate::safety::validate_push_args(&args[1..]);
    if !push_check.is_safe {
        return Err(push_check.reason.unwrap_or_default());
    }

    run_git(repo_path, &args)
}
