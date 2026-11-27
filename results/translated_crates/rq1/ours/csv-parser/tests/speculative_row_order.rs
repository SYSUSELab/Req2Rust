use csv_parser::parser::speculative::{
    SpeculativeParseValidator, CSVRowFragment, ParsedChunkRows,
};
use csv_parser::ParserDFAState;

#[test]
fn test_speculative_rows_in_order() {
    let mut validator = SpeculativeParseValidator::new(b',', b'"', vec![]);

    // chunk1: contains "abc,def\n" as complete row and "klm" as suffix
    let chunk1 = ParsedChunkRows {
        sequence: 0,
        offset: 0,
        data: b"abc,def\nklm".to_vec(),
        starts_at_record_boundary: true,
        scan_bom: false,
        prefix_fragment: None,
        complete_rows: vec![b"abc,def\n".to_vec()],
        suffix_fragment: Some(CSVRowFragment {
            bytes: b"klm".to_vec(),
            offset: 7,
            initial_state: ParserDFAState::default(),
            ending_state: ParserDFAState::default(),
        }),
        initial_state: ParserDFAState::default(),
        ending_state: ParserDFAState::default(),
        complete_prefix_length: 0,
        chunk_raw: None,
    };

    // chunk2: contains "nop,qrs\n" as prefix fragment, no complete rows
    let chunk2 = ParsedChunkRows {
        sequence: 1,
        offset: 9,
        data: b"nop,qrs\n".to_vec(),
        starts_at_record_boundary: false,
        scan_bom: false,
        prefix_fragment: Some(CSVRowFragment {
            bytes: b"nop,qrs\n".to_vec(),
            offset: 9,
            initial_state: ParserDFAState::default(),
            ending_state: ParserDFAState::default(),
        }),
        complete_rows: vec![],
        suffix_fragment: None,
        initial_state: ParserDFAState::default(),
        ending_state: ParserDFAState::default(),
        complete_prefix_length: 9,
        chunk_raw: None,
    };

    validator.validate_and_release(&chunk1).unwrap();
    validator.validate_and_release(&chunk2).unwrap();
    validator.finish();

    let output = validator.drain_output();

    assert_eq!(output.len(), 2, "expected 2 rows, got {:?}", output);
    assert_eq!(output[0], b"abc,def\n".to_vec());
    assert_eq!(output[1], b"klmnop,qrs\n".to_vec());
}
