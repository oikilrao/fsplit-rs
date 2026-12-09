use fsplit::splitter::{quote_field, split_record, split_records, SplitError};

#[test]
fn splits_multiple_rows() {
    let text = "name,city\nada,\"berlin, de\"\n";
    let rows = split_records(text, ',').unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1], vec!["ada", "berlin, de"]);
}

#[test]
fn skips_blank_lines() {
    let rows = split_records("a,b\n\n\nc,d\n", ',').unwrap();
    assert_eq!(rows.len(), 2);
}

#[test]
fn reports_dangling_escape() {
    let err = split_record("\"tail\\", ',', 4).unwrap_err();
    assert_eq!(err, SplitError::DanglingEscape { line: 4 });
}

#[test]
fn reports_unclosed_quote_line() {
    let err = split_record("\"still open", ',', 11).unwrap_err();
    assert_eq!(err, SplitError::UnclosedQuote { line: 11 });
}

#[test]
fn round_trips_quoted_fields() {
    let original = vec!["a,1".to_string(), "b\"2".to_string(), "plain".to_string()];
    let quoted: Vec<String> = original.iter().map(|f| quote_field(f, ',')).collect();
    let parsed = split_record(&quoted.join(","), ',', 1).unwrap();
    assert_eq!(parsed, original);
}

#[test]
fn empty_record_is_one_empty_field() {
    let row = split_record("", ',', 1).unwrap();
    assert_eq!(row, vec![""]);
}
