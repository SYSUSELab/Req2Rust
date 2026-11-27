//! String Utilities - String splitting, trimming, file path extraction.
//!
//! Equivalent to `OHOS::NativeRdb::StringUtils`.

/// Splits a string by a delimiter.
pub fn split(s: &str, delimiter: &str) -> Vec<String> {
    s.split(delimiter).map(|part| part.to_string()).collect()
}

/// Surrounds a string with the given prefix and suffix.
pub fn surround(s: &str, left: &str, right: &str) -> String {
    format!("{}{}{}", left, s, right)
}

/// Trims whitespace from both ends of a string.
pub fn trim(s: &str) -> String {
    s.trim().to_string()
}

/// Extracts the filename from a file path.
pub fn extract_file_name(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// Extracts the file stem (name without extension) from a path.
pub fn extract_file_stem(path: &str) -> String {
    std::path::Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// Extracts the parent directory from a path.
pub fn extract_parent_path(path: &str) -> String {
    std::path::Path::new(path)
        .parent()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// Returns the file extension.
pub fn extract_file_ext(path: &str) -> String {
    std::path::Path::new(path)
        .extension()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// Replaces a suffix in a string.
pub fn replace_suffix(s: &str, old_suffix: &str, new_suffix: &str) -> String {
    if s.ends_with(old_suffix) {
        let without_suffix = &s[..s.len() - old_suffix.len()];
        format!("{}{}", without_suffix, new_suffix)
    } else {
        s.to_string()
    }
}

/// Converts a string to snake_case (simple conversion).
pub fn to_snake_case(s: &str) -> String {
    let mut result = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            result.push('_');
        }
        result.push(c.to_lowercase().next().unwrap_or(c));
    }
    result
}
