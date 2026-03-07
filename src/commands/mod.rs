//! Git command implementations.
//!
//! Each submodule wraps a specific git command with safety validation
//! and structured output suitable for AI agents.

pub mod add;
pub mod blame;
pub mod commit;
pub mod diff;
pub mod log;
pub mod ls_files;
pub mod push;
pub mod show;

use std::process::Command;

use crate::safety;

/// Execute a git command in the given working directory and return stdout.
///
/// Validates arguments against blocked patterns before execution.
pub fn run_git(work_dir: &str, args: &[&str]) -> Result<String, String> {
    // Validate path
    let path_check = safety::validate_path(work_dir);
    if !path_check.is_safe {
        return Err(path_check.reason.unwrap_or_default());
    }

    // Validate arguments
    let args_check = safety::validate_args(args);
    if !args_check.is_safe {
        return Err(args_check.reason.unwrap_or_default());
    }

    let output = Command::new("git")
        .args(args)
        .current_dir(work_dir)
        .output()
        .map_err(|e| format!("Failed to execute git: {}", e))?;

    if output.status.success() {
        String::from_utf8(output.stdout)
            .map_err(|e| format!("Invalid UTF-8 in git output: {}", e))
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("git error (exit {}): {}", output.status, stderr))
    }
}
