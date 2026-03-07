//! `git commit` — create a new commit.

use super::run_git;

/// Run `git commit` with the given message.
///
/// Validates the commit message and prevents empty commits.
pub fn git_commit(repo_path: &str, message: &str) -> Result<String, String> {
    let msg_check = crate::safety::validate_commit_message(message);
    if !msg_check.is_safe {
        return Err(msg_check.reason.unwrap_or_default());
    }

    // Use -m flag with the message
    let args: Vec<&str> = vec!["commit", "-m", message];

    run_git(repo_path, &args)
}
