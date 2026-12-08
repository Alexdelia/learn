use crate::error::Error;

#[test]
fn parse_error_keeps_file_and_message() {
	let error = item::Error::Parse {
		message: "bad".to_owned(),
		what: "item".to_owned(),
	};

	assert_eq!(
		Error::from(error),
		Error::Parse {
			file: "item".to_owned(),
			message: "bad".to_owned(),
		}
	);
}

#[test]
fn store_error_is_kept() {
	let source = store::Error::NoItem("france".to_owned());

	assert_eq!(
		Error::from(item::Error::Store(source.clone())),
		Error::Store(source)
	);
}
