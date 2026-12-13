//! Shared fail-closed path contract for read-only policy and recovery models.

pub(crate) fn is_safe_relative_path(path: &str) -> bool {
    if path.is_empty()
        || path.len() > 4096
        || path.starts_with('/')
        || path.starts_with('\\')
        || path.contains('\0')
    {
        return false;
    }

    path.split(['/', '\\']).all(|part| {
        !part.is_empty()
            && part != "."
            && part != ".."
            && !part.contains(':')
            && !part.chars().any(char::is_control)
    })
}

#[cfg(test)]
mod tests {
    use super::is_safe_relative_path;

    #[test]
    fn accepts_only_canonical_relative_paths() {
        assert!(is_safe_relative_path("safe/item.tmp"));
        for path in [
            "C:\\outside",
            ".\\item.tmp",
            "safe/./item.tmp",
            "safe\0item.tmp",
            "../outside",
        ] {
            assert!(
                !is_safe_relative_path(path),
                "unsafe path accepted: {path:?}"
            );
        }
    }
}
