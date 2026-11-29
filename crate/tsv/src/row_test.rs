use crate::parse::parse;

#[test]
fn unknown_column_is_empty() {
	let row_list = parse("id\tname\na\tAlpha\n", &["id", "name"]).unwrap();

	assert_eq!(row_list[0].cell("number"), "");
}
