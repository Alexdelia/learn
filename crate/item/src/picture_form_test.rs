use crate::picture_form::picture_form_problem;
use crate::validate::Problem;

const HEAD: &str = "id = \"iron\"\n";

#[test]
fn inline_picture_array_is_problem() {
	let text =
		format!("{HEAD}picture = [{{ slot = 1, kind = \"use\", file = \"picture-1.jpg\" }}]\n");

	assert_eq!(
		picture_form_problem(&text),
		Some(Problem::InlinePictureArray)
	);
}

#[test]
fn picture_tables_are_no_problem() {
	let text = format!("{HEAD}\n[[picture]]\nslot = 1\n");

	assert_eq!(picture_form_problem(&text), None);
}

#[test]
fn item_without_picture_is_no_problem() {
	assert_eq!(picture_form_problem(HEAD), None);
}

#[test]
fn invalid_toml_is_left_to_the_parser() {
	assert_eq!(picture_form_problem("x = "), None);
}
