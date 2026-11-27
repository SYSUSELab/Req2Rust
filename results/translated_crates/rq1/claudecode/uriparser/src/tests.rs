#[cfg(test)]
mod tests {
    use crate::*;

    // ============================================================
    // URI 解析测试
    // ============================================================

    #[test]
    fn test_parse_simple_http() {
        let uri = parse_uri("http://example.com/path").unwrap();
        assert_eq!(uri.scheme.as_deref(), Some("http"));
        assert_eq!(uri.host_text.as_deref(), Some("example.com"));
        assert_eq!(uri.path_segments, vec!["path"]);
        assert!(uri.query.is_none());
        assert!(uri.fragment.is_none());
    }

    #[test]
    fn test_parse_full_uri() {
        let uri = parse_uri("http://user:pass@example.com:8080/path/to/res?q=1&k=2#frag").unwrap();
        assert_eq!(uri.scheme.as_deref(), Some("http"));
        assert_eq!(uri.user_info.as_deref(), Some("user:pass"));
        assert_eq!(uri.host_text.as_deref(), Some("example.com"));
        assert_eq!(uri.port_text.as_deref(), Some("8080"));
        assert_eq!(uri.path_segments, vec!["path", "to", "res"]);
        assert_eq!(uri.query.as_deref(), Some("q=1&k=2"));
        assert_eq!(uri.fragment.as_deref(), Some("frag"));
    }

    #[test]
    fn test_parse_https() {
        let uri = parse_uri("https://www.example.com/").unwrap();
        assert_eq!(uri.scheme.as_deref(), Some("https"));
        assert_eq!(uri.host_text.as_deref(), Some("www.example.com"));
        assert_eq!(uri.path_segments, vec![""]);
    }

    #[test]
    fn test_parse_urn() {
        let uri = parse_uri("urn:example:animal:ferret:nose").unwrap();
        assert_eq!(uri.scheme.as_deref(), Some("urn"));
        assert_eq!(uri.path_segments, vec!["example:animal:ferret:nose"]);
    }

    #[test]
    fn test_parse_relative_ref() {
        let uri = parse_uri("/relative/path").unwrap();
        assert!(uri.scheme.is_none());
        assert!(uri.absolute_path);
        assert_eq!(uri.path_segments, vec!["relative", "path"]);
    }

    #[test]
    fn test_parse_query_only() {
        let uri = parse_uri("?query=value").unwrap();
        assert_eq!(uri.query.as_deref(), Some("query=value"));
    }

    #[test]
    fn test_parse_fragment_only() {
        let uri = parse_uri("#section").unwrap();
        assert_eq!(uri.fragment.as_deref(), Some("section"));
    }

    #[test]
    fn test_parse_empty_path_with_host() {
        let uri = parse_uri("http://example.com").unwrap();
        assert_eq!(uri.scheme.as_deref(), Some("http"));
        assert_eq!(uri.host_text.as_deref(), Some("example.com"));
    }

    #[test]
    fn test_parse_ipv4_host() {
        let uri = parse_uri("http://192.168.1.1/path").unwrap();
        assert_eq!(uri.host_text.as_deref(), Some("192.168.1.1"));
        assert!(matches!(uri.host_data, HostData::Ip4(_)));
    }

    #[test]
    fn test_parse_userinfo_only() {
        let uri = parse_uri("http://user@host.com/path").unwrap();
        assert_eq!(uri.user_info.as_deref(), Some("user"));
        assert_eq!(uri.host_text.as_deref(), Some("host.com"));
    }

    #[test]
    fn test_parse_percent_encoded() {
        let uri = parse_uri("http://example.com/path%20with%20spaces").unwrap();
        assert_eq!(uri.path_segments, vec!["path%20with%20spaces"]);
    }

    // ============================================================
    // IPv4 解析测试
    // ============================================================

    #[test]
    fn test_ip4_parse_simple() {
        let ip4 = crate::ip4::parse_ip_four_address("192.168.1.1").unwrap();
        assert_eq!(ip4.data, [192, 168, 1, 1]);
    }

    #[test]
    fn test_ip4_parse_all_zeros() {
        let ip4 = crate::ip4::parse_ip_four_address("0.0.0.0").unwrap();
        assert_eq!(ip4.data, [0, 0, 0, 0]);
    }

    #[test]
    fn test_ip4_parse_max() {
        let ip4 = crate::ip4::parse_ip_four_address("255.255.255.255").unwrap();
        assert_eq!(ip4.data, [255, 255, 255, 255]);
    }

    #[test]
    fn test_ip4_invalid() {
        assert!(crate::ip4::parse_ip_four_address("256.1.1.1").is_err());
        assert!(crate::ip4::parse_ip_four_address("1.1.1").is_err());
        assert!(crate::ip4::parse_ip_four_address("abc.def.ghi.jkl").is_err());
    }

    // ============================================================
    // 百分号编解码测试
    // ============================================================

    #[test]
    fn test_escape_spaces() {
        let encoded = escape("hello world", false, false);
        assert_eq!(encoded, "hello%20world");
    }

    #[test]
    fn test_escape_space_to_plus() {
        let encoded = escape("hello world", true, false);
        assert_eq!(encoded, "hello+world");
    }

    #[test]
    fn test_unescape_in_place() {
        let decoded = unescape("hello%20world");
        assert_eq!(decoded, "hello world");
    }

    #[test]
    fn test_unescape_plus_to_space() {
        let decoded = unescape_ex("hello+world", true, BreakConversion::DontTouch);
        assert_eq!(decoded, "hello world");
    }

    #[test]
    fn test_escape_unreserved_unchanged() {
        let encoded = escape("abc123-._~", false, false);
        assert_eq!(encoded, "abc123-._~");
    }

    // ============================================================
    // URI 重组测试
    // ============================================================

    #[test]
    fn test_uri_to_string() {
        let uri = parse_uri("http://example.com/path?q=v#f").unwrap();
        assert_eq!(uri.to_string(), "http://example.com/path?q=v#f");
    }

    #[test]
    fn test_uri_to_string_with_port() {
        let uri = parse_uri("http://example.com:8080/path").unwrap();
        assert_eq!(uri.to_string(), "http://example.com:8080/path");
    }

    #[test]
    fn test_uri_to_string_with_userinfo() {
        let uri = parse_uri("http://user:pass@example.com/path").unwrap();
        assert_eq!(uri.to_string(), "http://user:pass@example.com/path");
    }

    // ============================================================
    // URI 比较测试
    // ============================================================

    #[test]
    fn test_equals_same_uri() {
        let a = parse_uri("http://example.com/path").unwrap();
        let b = parse_uri("http://example.com/path").unwrap();
        assert!(equals_uri(&a, &b));
    }

    #[test]
    fn test_equals_different_scheme() {
        let a = parse_uri("http://example.com/path").unwrap();
        let b = parse_uri("https://example.com/path").unwrap();
        assert!(!equals_uri(&a, &b));
    }

    #[test]
    fn test_equals_different_path() {
        let a = parse_uri("http://example.com/a").unwrap();
        let b = parse_uri("http://example.com/b").unwrap();
        assert!(!equals_uri(&a, &b));
    }

    // ============================================================
    // URI 归一化测试
    // ============================================================

    #[test]
    fn test_normalize_scheme_lowercase() {
        let mut uri = parse_uri("HTTP://EXAMPLE.COM/").unwrap();
        normalize_uri_ex(&mut uri, NormalizationMask::SCHEME).unwrap();
        assert_eq!(uri.scheme.as_deref(), Some("http"));
    }

    #[test]
    fn test_normalize_host_lowercase() {
        let mut uri = parse_uri("http://EXAMPLE.COM/").unwrap();
        normalize_uri_ex(&mut uri, NormalizationMask::HOST).unwrap();
        assert_eq!(uri.host_text.as_deref(), Some("example.com"));
    }

    #[test]
    fn test_normalize_mask_required() {
        let uri = parse_uri("HTTP://EXAMPLE.COM/").unwrap();
        let mask = normalize_mask_required(&uri);
        assert!(mask & NormalizationMask::SCHEME != 0);
        assert!(mask & NormalizationMask::HOST != 0);
    }

    // ============================================================
    // 查询字符串测试
    // ============================================================

    #[test]
    fn test_compose_query() {
        let items = vec![
            QueryItem { key: "q".to_string(), value: Some("v".to_string()) },
            QueryItem { key: "k".to_string(), value: Some("w".to_string()) },
        ];
        let s = compose_query(&items);
        assert_eq!(s, "q=v&k=w");
    }

    #[test]
    fn test_dissect_query() {
        let (items, count) = dissect_query("q=v&k=w").unwrap();
        assert_eq!(count, 2);
        assert_eq!(items[0].key, "q");
        assert_eq!(items[0].value.as_deref(), Some("v"));
        assert_eq!(items[1].key, "k");
        assert_eq!(items[1].value.as_deref(), Some("w"));
    }

    #[test]
    fn test_dissect_query_key_only() {
        let (items, count) = dissect_query("key&foo=bar").unwrap();
        assert_eq!(count, 2);
        assert_eq!(items[0].key, "key");
        assert!(items[0].value.is_none());
        assert_eq!(items[1].key, "foo");
        assert_eq!(items[1].value.as_deref(), Some("bar"));
    }

    // ============================================================
    // 文件名转换测试
    // ============================================================

    #[test]
    fn test_unix_filename_to_uri_absolute() {
        let result = unix_filename_to_uri("/bin/bash").unwrap();
        assert_eq!(result, "file:///bin/bash");
    }

    #[test]
    fn test_unix_filename_to_uri_relative() {
        let result = unix_filename_to_uri("relative/path").unwrap();
        assert_eq!(result, "relative/path");
    }

    #[test]
    fn test_uri_to_unix_filename() {
        let result = uri_to_unix_filename("file:///bin/bash").unwrap();
        assert_eq!(result, "/bin/bash");
    }

    // ============================================================
    // 引用解析测试
    // ============================================================

    #[test]
    fn test_resolve_relative() {
        let base = parse_uri("http://a/b/c/d;p?q").unwrap();
        let relative = parse_uri("g").unwrap();
        let resolved = add_base_uri_ex(
            &relative, &base, ResolutionOptions::default(),
        ).unwrap();
        assert_eq!(resolved.to_string(), "http://a/b/c/g");
    }

    #[test]
    fn test_resolve_absolute_path() {
        let base = parse_uri("http://a/b/c/d;p?q").unwrap();
        let relative = parse_uri("/g").unwrap();
        let resolved = add_base_uri_ex(
            &relative, &base, ResolutionOptions::default(),
        ).unwrap();
        assert_eq!(resolved.to_string(), "http://a/g");
    }

    #[test]
    fn test_resolve_scheme_change() {
        let base = parse_uri("http://a/b/c/d;p?q").unwrap();
        let relative = parse_uri("https://example.com/new").unwrap();
        let resolved = add_base_uri_ex(
            &relative, &base, ResolutionOptions::default(),
        ).unwrap();
        assert_eq!(resolved.scheme.as_deref(), Some("https"));
    }

    // ============================================================
    // remove_base_uri 测试
    // ============================================================

    #[test]
    fn test_remove_base_different_scheme() {
        let base = parse_uri("http://example.com/").unwrap();
        let source = parse_uri("https://example.com/path").unwrap();
        let result = remove_base_uri(&source, &base, false).unwrap();
        assert_eq!(result.scheme.as_deref(), Some("https"));
    }
}
