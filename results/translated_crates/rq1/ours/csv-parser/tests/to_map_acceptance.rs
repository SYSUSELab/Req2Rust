use csv_parser::{CSVReader, CSVFormat, VariableColumnPolicy, CsvError};

#[test]
fn test_to_map_extra_fields_should_fail() {
    // CSV with header "A,B" and a data row with three fields.
    let csv_data = b"A,B\n1,2,3\n";
    let mut format = CSVFormat::default();
    format.header_row(0);
    format.variable_columns(VariableColumnPolicy::Keep);
    let reader = CSVReader::new_from_stream(
        Box::new(std::io::Cursor::new(csv_data.to_vec())),
        Some(format.clone()),
    )
    .unwrap();
    let mut reader = reader;
    let row = reader.read_row().unwrap().expect("Expected one data row");
    // row has 3 fields, but col_names has 2 entries -> to_map should fail.
    let result = row.to_map(None);
    assert!(result.is_err(), "Expected error for extra fields");
    match result.unwrap_err() {
        CsvError::OutOfRange(msg) => {
            assert!(msg.contains("column index out of bounds"), "Unexpected OutOfRange message: {}", msg);
        }
        e => panic!("Expected OutOfRange, got {:?}", e),
    }
}

#[test]
fn test_to_map_equal_fields_and_col_names_succeeds() {
    let csv_data = b"A,B\n1,2\n";
    let mut format = CSVFormat::default();
    format.header_row(0);
    let reader = CSVReader::new_from_stream(
        Box::new(std::io::Cursor::new(csv_data.to_vec())),
        Some(format.clone()),
    )
    .unwrap();
    let mut reader = reader;
    let row = reader.read_row().unwrap().expect("Expected one data row");
    let map = row.to_map(None).expect("to_map should succeed");
    assert_eq!(map.get("A"), Some(&"1".to_string()));
    assert_eq!(map.get("B"), Some(&"2".to_string()));
}
