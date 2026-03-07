//! `git log` — show commit history.

use super::run_git;

/// Run `git log` with structured output.
///
/// Returns commit history formatted for easy parsing by AI agents.
pub fn git_log(
    repo_path: &str,
    max_count: u32,
    oneline: bool,
    target: Option<&str>,
    paths: &[String],
) -> Result<String, String> {
    let count_str = format!("--max-count={}", max_count.min(200));
    let mut args: Vec<&str> = vec!["log", &count_str];

    if oneline {
        args.push("--oneline");
    } else {
        args.push("--format=%H%n%an <%ae>%n%ai%n%s%n%b%n---");
    }

    if let Some(t) = target {
        crate::safety::validate_ref_name(t)
            .is_safe
            .then_some(())
            .ok_or_else(|| format!("Invalid ref: {}", t))?;
        args.push(t);
    }

    if !paths.is_empty() {
        args.push("--");
        for p in paths {
            args.push(p.as_str());
        }
    }

    run_git(repo_path, &args)
}
