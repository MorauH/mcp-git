//! `git blame` — show what revision and author last modified each line.

use super::run_git;

/// Run `git blame` on a specific file.
///
/// Optionally restricts output to a line range.
pub fn git_blame(
    repo_path: &str,
    file: &str,
    line_start: Option<u32>,
    line_end: Option<u32>,
) -> Result<String, String> {
    crate::safety::validate_path(file)
        .is_safe
        .then_some(())
        .ok_or_else(|| format!("Invalid file path: {}", file))?;

    let range_str;
    let mut args: Vec<&str> = vec!["blame"];

    if let (Some(start), Some(end)) = (line_start, line_end) {
        range_str = format!("-L{},{}", start, end);
        args.push(&range_str);
    }

    args.push("--");
    args.push(file);

    run_git(repo_path, &args)
}
