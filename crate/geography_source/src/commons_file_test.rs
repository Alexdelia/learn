use crate::commons_file::commons_file;

#[test]
fn file_path_url_gives_decoded_title() {
	assert_eq!(
		commons_file(
			"http://commons.wikimedia.org/wiki/Special:FilePath/Flag%20of%20Guadeloupe%20%28Local%29.svg"
		),
		"Flag of Guadeloupe (Local).svg"
	);
}

#[test]
fn non_ascii_title_decoded() {
	assert_eq!(
		commons_file(
			"http://commons.wikimedia.org/wiki/Special:FilePath/Flag%20of%20C%C3%B4te.svg"
		),
		"Flag of C\u{f4}te.svg"
	);
}
