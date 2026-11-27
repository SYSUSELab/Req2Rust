#[cfg(test)]
mod acceptance_tests {
    use csv_parser::ColNames;
    use csv_parser::ColumnNamePolicy;

    #[test]
    fn test_case_insensitive() {
        let mut cn = ColNames::new();
        cn.set_policy(ColumnNamePolicy::CaseInsensitive);
        cn.set_col_names(vec!["Name".to_string()]);
        assert_eq!(cn.index_of("name"), Some(0));
        assert_eq!(cn.index_of("Name"), Some(0));
    }

    #[test]
    fn test_exact() {
        let mut cn = ColNames::new();
        cn.set_policy(ColumnNamePolicy::Exact);
        cn.set_col_names(vec!["Name".to_string()]);
        assert_eq!(cn.index_of("Name"), Some(0));
        assert_eq!(cn.index_of("name"), None);
    }

    #[test]
    fn test_names_preserved() {
        let mut cn = ColNames::new();
        cn.set_col_names(vec!["Name".to_string()]);
        assert_eq!(cn.names, vec!["Name".to_string()]);
    }

    #[test]
    fn test_policy_ordering() {
        let mut cn = ColNames::new();
        cn.set_col_names(vec!["Color".to_string(), "Size".to_string()]);
        // policy changed after set_col_names; map still built with exact keys
        cn.set_policy(ColumnNamePolicy::CaseInsensitive);
        // lookup under new policy (CI) but map unchanged: exact keys, so lowercased query not found
        assert_eq!(cn.index_of("Color"), None); // lowercased to "color", not in map
        assert_eq!(cn.index_of("color"), None);
        // after rebuild (calling set_col_names again), CI applies
        cn.set_col_names(cn.names.clone());
        assert_eq!(cn.index_of("color"), Some(0));
        assert_eq!(cn.index_of("Color"), Some(0)); // CI also matches uppercase
    }
}
