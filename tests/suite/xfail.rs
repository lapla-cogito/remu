//! The list of known failures, `tests/xfail.txt`.

const HEADER: &str = "\
# Known failures of the test suite, one test name per line.
#
# A test listed here is still run and is required to FAIL. Once the underlying bug is fixed,
# the suite fails until the entry is removed, so a fixed bug cannot stay listed and a new
# failure cannot hide here unnoticed.
#
# Remove single entries by hand, or regenerate the whole list with:
#
#     REMU_BLESS=1 cargo test --test suite
#
# and review the diff: removed lines are fixes, added lines are regressions.
";

pub fn path() -> std::path::PathBuf {
    crate::program::tests_dir().join("xfail.txt")
}

/// Reads the list. A missing file is an empty list.
pub fn load() -> Result<std::collections::BTreeSet<String>, String> {
    let text = match std::fs::read_to_string(path()) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(std::format!("cannot read {}: {e}", path().display())),
    };
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect())
}

pub fn save(entries: &std::collections::BTreeSet<String>) -> Result<(), String> {
    let mut text = String::from(HEADER);
    for entry in entries {
        text.push('\n');
        text.push_str(entry);
    }
    text.push('\n');
    std::fs::write(path(), text).map_err(|e| std::format!("cannot write {}: {e}", path().display()))
}
