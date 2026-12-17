use std::fs;
use std::path::{Component, Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PathGuardError {
    #[error("Empty or invalid path")]
    InvalidPath,
    #[error("Path traversal '..' is not allowed")]
    TraversalAttempt,
    #[error("Path resolves to a protected system or credential directory")]
    ProtectedPath,
    #[error("Path is outside authorized workspaces")]
    OutsideWorkspace,
}

fn expand_home(raw: &str) -> PathBuf {
    if let Some(rest) = raw.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(raw)
}

fn canonicalize_allowing_missing_leaf(path: &Path) -> Result<PathBuf, PathGuardError> {
    if path.exists() {
        return fs::canonicalize(path).map_err(|_| PathGuardError::InvalidPath);
    }
    let mut existing = path.to_path_buf();
    let mut suffix = Vec::new();
    while !existing.exists() {
        let name = existing.file_name().ok_or(PathGuardError::InvalidPath)?.to_os_string();
        suffix.push(name);
        existing = existing.parent().ok_or(PathGuardError::InvalidPath)?.to_path_buf();
    }
    let mut base = fs::canonicalize(existing).map_err(|_| PathGuardError::InvalidPath)?;
    for part in suffix.into_iter().rev() {
        base.push(part);
    }
    Ok(base)
}

pub fn validate_workspace_path(raw_path: &str, authorized_roots: &[PathBuf]) -> Result<PathBuf, PathGuardError> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Err(PathGuardError::InvalidPath);
    }
    let expanded = expand_home(trimmed);
    for comp in expanded.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(PathGuardError::TraversalAttempt);
        }
    }

    let canonical = canonicalize_allowing_missing_leaf(&expanded)?;
    let canonical_str = canonical.to_string_lossy();

    let denied_prefixes = ["/System", "/Library/Keychains", "/etc", "/private/etc", "/var/root"];
    if denied_prefixes.iter().any(|p| canonical_str.starts_with(p)) {
        return Err(PathGuardError::ProtectedPath);
    }
    if canonical_str.contains("/.ssh") || canonical_str.contains("/.gnupg") {
        return Err(PathGuardError::ProtectedPath);
    }

    for root in authorized_roots {
        if let Ok(canon_root) = fs::canonicalize(root) {
            if canonical.starts_with(&canon_root) {
                return Ok(canonical);
            }
        }
    }
    Err(PathGuardError::OutsideWorkspace)
}
