use crate::error::Error;
use crate::parse::parse;
use crate::row::Row;

const HEADER: [&str; 3] = ["id", "name", "number"];

fn cell_list(row: &Row) -> [&str; 3] {
	HEADER.map(|name| row.cell(name))
}

#[test]
fn parses_rows_after_header() {
	let row_list = parse("id\tname\tnumber\na\tAlpha\t1\nb\tBeta\t2\n", &HEADER).unwrap();

	assert_eq!(
		row_list.iter().map(cell_list).collect::<Vec<_>>(),
		[["a", "Alpha", "1"], ["b", "Beta", "2"]]
	);
}

#[test]
fn row_knows_its_line() {
	let row_list = parse("id\tname\tnumber\na\tAlpha\t1\nb\tBeta\t2\n", &HEADER).unwrap();

	assert_eq!(row_list.iter().map(Row::line).collect::<Vec<_>>(), [2, 3]);
}

#[test]
fn empty_cell_is_empty_string() {
	let row_list = parse("id\tname\tnumber\na\t\t\n", &HEADER).unwrap();

	assert_eq!(cell_list(&row_list[0]), ["a", "", ""]);
}

#[test]
fn wrong_header_is_error() {
	let error = parse("id\tname\n", &HEADER).unwrap_err();

	assert_eq!(
		error,
		Error::Header {
			found: "id\tname".to_owned()
		}
	);
}

#[test]
fn empty_text_is_header_error() {
	let error = parse("", &HEADER).unwrap_err();

	assert_eq!(
		error,
		Error::Header {
			found: String::new()
		}
	);
}

#[test]
fn wrong_cell_count_names_line() {
	let error = parse("id\tname\tnumber\na\tAlpha\t1\n\nb\tBeta\t2\n", &HEADER).unwrap_err();

	assert_eq!(
		error,
		Error::CellCount {
			expected: 3,
			found: 1,
			line: 3
		}
	);
}

#[test]
fn missing_trailing_newline_is_accepted() {
	let row_list = parse("id\tname\tnumber\na\tAlpha\t1", &HEADER).unwrap();

	assert_eq!(row_list.len(), 1);
}

#[test]
fn header_only_has_no_row() {
	assert_eq!(parse("id\tname\tnumber\n", &HEADER).unwrap(), Vec::new());
}
