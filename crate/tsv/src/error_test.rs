use crate::error::Error;

#[test]
fn header_display_shows_found() {
	assert_eq!(
		Error::Header {
			found: "a".to_owned()
		}
		.to_string(),
		"wrong header: a"
	);
}

#[test]
fn cell_count_display_names_line() {
	assert_eq!(
		Error::CellCount {
			expected: 6,
			found: 1,
			line: 3
		}
		.to_string(),
		"line 3: 1 cells, expected 6"
	);
}

#[test]
fn cell_display_names_row_and_column() {
	assert_eq!(
		Error::Cell { column: 2, row: 5 }.to_string(),
		"row 5 column 2: cell holds a tab or newline"
	);
}
