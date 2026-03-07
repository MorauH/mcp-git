//! Argument validation and blocked patterns for safe git operations.
//!
//! Provides guardrails to prevent destructive or dangerous git commands
//! from being executed by AI agents.

/// Patterns that are never allowed in any git argument.
const BLOCKED_PATTERNS: &[&str] = &[
    "--force",
    "-f",
    "--force-with-lease",
    "--mirror",
    "--hard",
    "--mixed",       // git reset --mixed
    "--delete",      // git push --delete
    "--prune",
    "--no-verify",
    "--allow-empty",
    "push --all",
    "rebase",
    "reset",
    "cherry-pick",
    "reflog",
    "filter-branch",
    "gc",
    "fsck",
    "stash",
];

/// Additional patterns blocked specifically for push operations.
const PUSH_BLOCKED_PATTERNS: &[&str] = &[
    "--force",
    "-f",
    "--force-with-lease",
    "--delete",
    "--mirror",
    "--all",
    "--tags",
    "--no-verify",
];

/// Patterns blocked in path arguments to prevent path traversal.
const PATH_BLOCKED_PATTERNS: &[&str] = &[
    "..",
    "~",
    "/etc",
    "/root",
    "/home",
    "/tmp",
];

/// Result of a safety validation check.
#[derive(Debug)]
pub struct ValidationResult {
    pub is_safe: bool,
    pub reason: Option<String>,
}

impl ValidationResult {
    pub fn safe() -> Self {
        Self {
            is_safe: true,
            reason: None,
        }
    }

    pub fn blocked(reason: impl Into<String>) -> Self {
        Self {
            is_safe: false,
            reason: Some(reason.into()),
        }
    }
}

/// Validate that a list of arguments contains no blocked patterns.
pub fn validate_args(args: &[&str]) -> ValidationResult {
    let joined = args.join(" ");
    for pattern in BLOCKED_PATTERNS {
        if joined.contains(pattern) {
            return ValidationResult::blocked(format!(
                "Blocked pattern '{}' found in arguments",
                pattern
            ));
        }
    }
    ValidationResult::safe()
}

/// Validate arguments specifically for push operations (stricter).
pub fn validate_push_args(args: &[&str]) -> ValidationResult {
    for arg in args {
        for pattern in PUSH_BLOCKED_PATTERNS {
            if arg == pattern {
                return ValidationResult::blocked(format!(
                    "Blocked push argument: '{}'",
                    pattern
                ));
            }
        }
    }
    ValidationResult::safe()
}

/// Validate that a path does not attempt traversal or access sensitive dirs.
pub fn validate_path(path: &str) -> ValidationResult {
    for pattern in PATH_BLOCKED_PATTERNS {
        if path.contains(pattern) {
            return ValidationResult::blocked(format!(
                "Blocked path pattern '{}' in: {}",
                pattern, path
            ));
        }
    }
    ValidationResult::safe()
}

/// Validate a commit message is reasonable.
pub fn validate_commit_message(msg: &str) -> ValidationResult {
    if msg.trim().is_empty() {
        return ValidationResult::blocked("Commit message cannot be empty");
    }
    if msg.len() > 5000 {
        return ValidationResult::blocked("Commit message too long (max 5000 chars)");
    }
    ValidationResult::safe()
}

/// Validate a branch name (no special characters that could be shell-injected).
pub fn validate_ref_name(name: &str) -> ValidationResult {
    if name.is_empty() {
        return ValidationResult::blocked("Ref name cannot be empty");
    }
    // Allow alphanumeric, hyphens, underscores, slashes, dots
    if !name
        .chars()
        .all(|c| c.is_alphanumeric() || "-_/.@".contains(c))
    {
        return ValidationResult::blocked(format!(
            "Ref name contains invalid characters: '{}'",
            name
        ));
    }
    // Block double dots (range syntax abuse)
    if name.contains("..") {
        return ValidationResult::blocked("Ref name cannot contain '..'");
    }
    ValidationResult::safe()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blocked_force_push() {
        let result = validate_push_args(&["--force"]);
        assert!(!result.is_safe);
    }

    #[test]
    fn test_safe_push() {
        let result = validate_push_args(&["origin", "main"]);
        assert!(result.is_safe);
    }

    #[test]
    fn test_valid_branch() {
        let result = validate_ref_name("feature/my-branch");
        assert!(result.is_safe);
    }

    #[test]
    fn test_blocked_path_traversal() {
        let result = validate_path("../../etc/passwd");
        assert!(!result.is_safe);
    }

    #[test]
    fn test_empty_commit_message() {
        let result = validate_commit_message("");
        assert!(!result.is_safe);
    }
}
