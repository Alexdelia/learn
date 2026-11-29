use crate::error::Error;
use crate::parse::parse;
use crate::render::render;

const HEADER: [&str; 2] = ["id", "name"];

fn row(id: &str, name: &str) -> Vec<String> {
	vec![id.to_owned(), name.to_owned()]
}

#[test]
fn render_then_parse_round_trips() {
	let row_list = vec![row("a", "W\u{f6}hler"), row("b", "")];

	let text = render(&HEADER, &row_list).unwrap();

	assert_eq!(text, "id\tname\na\tW\u{f6}hler\nb\t\n");
	let parsed: Vec<Vec<String>> = parse(&text, &HEADER)
		.unwrap()
		.iter()
		.map(|row| HEADER.map(|name| row.cell(name).to_owned()).to_vec())
		.collect();
	assert_eq!(parsed, row_list);
}

#[test]
fn tab_in_cell_is_error() {
	let error = render(&HEADER, &[row("a", "x"), row("b", "y\tz")]).unwrap_err();

	assert_eq!(error, Error::Cell { column: 2, row: 2 });
}

#[test]
fn newline_in_cell_is_error() {
	let error = render(&HEADER, &[row("a\nb", "x")]).unwrap_err();

	assert_eq!(error, Error::Cell { column: 1, row: 1 });
}
