// topic_matcher.rs - MQTT 话题匹配器
// 对应 C++ 文件: include/mqtt/topic_matcher.h

/// MQTT 话题匹配器 — 检查话题名是否匹配话题过滤器（包括通配符）
/// MQTT 通配符规则:
/// - '+' 匹配单个话题级别
/// - '#' 匹配任意数量的后续级别（必须是最后一个字符，且前面必须是 '/'）
/// - 话题级别由 '/' 分隔
pub struct TopicMatcher;

impl TopicMatcher {
    /// 检查话题名是否匹配过滤器
    /// 根据 MQTT v3.1.1 4.7 节:
    /// - 话题过滤器和话题名中不能包含空级别
    /// - 话题名中不允许包含通配符
    /// - '#' 必须是最后一个字符，且前面必须是 '/'
    pub fn matches(topic_filter: &str, topic_name: &str) -> bool {
        // 快速检查：如果都没有通配符，直接比较
        if !topic_filter.contains('+') && !topic_filter.contains('#') {
            return topic_filter == topic_name;
        }

        let filter_parts: Vec<&str> = topic_filter.split('/').collect();
        let name_parts: Vec<&str> = topic_name.split('/').collect();

        Self::matches_parts(&filter_parts, &name_parts)
    }

    /// 检查分割后的话题部分是否匹配
    fn matches_parts(filter: &[&str], name: &[&str]) -> bool {
        let mut fi = 0;
        let mut ni = 0;

        while fi < filter.len() {
            let fp = filter[fi];

            match fp {
                "#" => {
                    // '#' 匹配剩余全部级别
                    // 根据规范，'#' 必须是最后一个字符
                    return fi == filter.len() - 1;
                }
                "+" => {
                    // '+' 匹配单个级别
                    if ni >= name.len() {
                        return false;
                    }
                    fi += 1;
                    ni += 1;
                }
                _ => {
                    // 普通字符串匹配
                    if ni >= name.len() || fp != name[ni] {
                        return false;
                    }
                    fi += 1;
                    ni += 1;
                }
            }
        }

        // 所有过滤器部分都消耗完了，名字也必须是完整的
        ni == name.len()
    }

    /// 检查话题名是否匹配多个过滤器中的任意一个
    pub fn matches_any(topic_filters: &[String], topic_name: &str) -> bool {
        topic_filters.iter().any(|f| Self::matches(f, topic_name))
    }

    /// 验证话题过滤器是否合法
    pub fn validate_filter(topic_filter: &str) -> Result<(), String> {
        if topic_filter.is_empty() {
            return Err("Topic filter cannot be empty".into());
        }

        // 检查是否包含空级别（连续 '/' 或开头/结尾的 '/'）
        if topic_filter.starts_with('/') {
            return Err("Topic filter cannot start with '/'".into());
        }
        if topic_filter.ends_with('/') && !topic_filter.ends_with("/#") {
            return Err("Topic filter cannot end with '/' (except '/#')".into());
        }
        if topic_filter.contains("//") {
            return Err("Topic filter cannot contain empty levels ('//')".into());
        }

        // 检查通配符合法性
        if let Some(pos) = topic_filter.find('#') {
            // '#' 必须是最后一个字符，且前面必须是 '/' 或作为整个字符串
            if pos != topic_filter.len() - 1 {
                return Err("'#' must be the last character in the topic filter".into());
            }
            if pos > 0 && topic_filter.as_bytes()[pos - 1] != b'/' {
                return Err("'#' must be preceded by '/' or be the entire filter".into());
            }
        }

        // '+' 不能出现在不允许的位置（但 '+' 可以出现在任何级别）
        Ok(())
    }

    /// 验证话题名是否合法
    pub fn validate_topic_name(topic_name: &str) -> Result<(), String> {
        if topic_name.is_empty() {
            return Err("Topic name cannot be empty".into());
        }

        // 话题名中不能包含通配符
        if topic_name.contains('+') || topic_name.contains('#') {
            return Err("Topic name cannot contain wildcards ('+' or '#')".into());
        }

        // 不能有空级别
        if topic_name.starts_with('/') || topic_name.ends_with('/') || topic_name.contains("//") {
            return Err("Topic name cannot contain empty levels".into());
        }

        // 不能包含 null 字符
        if topic_name.contains('\0') {
            return Err("Topic name cannot contain null characters".into());
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exact_match() {
        assert!(TopicMatcher::matches("sport/tennis", "sport/tennis"));
        assert!(!TopicMatcher::matches("sport/tennis", "sport/football"));
    }

    #[test]
    fn test_single_level_wildcard() {
        assert!(TopicMatcher::matches("sport/+/player1", "sport/tennis/player1"));
        assert!(TopicMatcher::matches("sport/+/player1", "sport/football/player1"));
        assert!(!TopicMatcher::matches("sport/+/player1", "sport/tennis"));
        assert!(!TopicMatcher::matches("sport/+/player1", "sport/tennis/team/player1"));
    }

    #[test]
    fn test_multi_level_wildcard() {
        assert!(TopicMatcher::matches("sport/#", "sport/tennis/player1"));
        assert!(TopicMatcher::matches("sport/#", "sport/tennis"));
        assert!(TopicMatcher::matches("sport/#", "sport"));
        assert!(TopicMatcher::matches("#", "anything"));
        assert!(TopicMatcher::matches("#", "a/b/c/d/e"));
    }

    #[test]
    fn test_combined_wildcards() {
        assert!(TopicMatcher::matches("+/tennis/#", "sport/tennis/player1"));
        assert!(TopicMatcher::matches("+/tennis/#", "game/tennis/player1/score"));
        assert!(!TopicMatcher::matches("+/tennis/#", "sport/football/player1"));
    }

    #[test]
    fn test_validate_filter() {
        assert!(TopicMatcher::validate_filter("sport/tennis").is_ok());
        assert!(TopicMatcher::validate_filter("sport/+").is_ok());
        assert!(TopicMatcher::validate_filter("sport/#").is_ok());
        assert!(TopicMatcher::validate_filter("#").is_ok());
        assert!(TopicMatcher::validate_filter("").is_err());
        assert!(TopicMatcher::validate_filter("sport/#/extra").is_err());
        assert!(TopicMatcher::validate_filter("sport#").is_err());
    }
}
