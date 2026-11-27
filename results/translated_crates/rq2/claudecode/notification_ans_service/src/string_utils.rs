/// String utility functions
/// Matching OHOS Notification::StringUtils
pub struct StringUtils;

impl StringUtils {
    /// Split a string by delimiter
    pub fn split(content: &str, delim: char) -> Vec<String> {
        content.split(delim).map(|s| s.to_string()).collect()
    }

    /// Convert a string to int32
    pub fn string_to_int(s: &str) -> i32 {
        s.parse().unwrap_or(0)
    }

    /// Convert a string to int64
    pub fn string_to_int64(s: &str) -> i64 {
        s.parse().unwrap_or(0)
    }

    /// Convert a vector of i64 to string
    pub fn vector_to_string(data: &[i64]) -> String {
        data.iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(",")
    }

    /// Convert a string to vector of i64
    pub fn string_to_vector(s: &str) -> Vec<i64> {
        if s.is_empty() {
            return Vec::new();
        }
        s.split(',')
            .filter_map(|v| v.parse().ok())
            .collect()
    }

    /// Find the last occurrence of a string in another string
    pub fn find_last_string(find: &str, input: &str) -> String {
        if let Some(pos) = input.rfind(find) {
            input[pos + find.len()..].to_string()
        } else {
            String::new()
        }
    }

    /// Extract a unique identifier from a key string
    pub fn sub_unique_identify_from_string(find: &str, key: &str) -> String {
        if let Some(pos) = key.find(find) {
            key[pos + find.len()..].to_string()
        } else {
            key.to_string()
        }
    }

    /// Check if a string starts with a prefix
    pub fn starts_with(s: &str, prefix: &str) -> bool {
        s.starts_with(prefix)
    }

    /// Check if a string contains a substring
    pub fn contains(s: &str, substring: &str) -> bool {
        s.contains(substring)
    }

    /// Trim whitespace from both ends
    pub fn trim(s: &str) -> String {
        s.trim().to_string()
    }
}
