use crate::picture::Picture;
use crate::picture_kind::PictureKind;
use crate::picture_media::{media_name, picture_field_pair, picture_media_name};

const MODEL: &str = "learn-geography";

fn picture(file: &str, slot: u8) -> Picture {
	Picture {
		author: String::new(),
		caption: String::new(),
		description: String::new(),
		file: file.to_owned(),
		framing: None,
		kind: PictureKind::Flag,
		license: String::new(),
		slot,
		source: String::new(),
	}
}

#[test]
fn media_name_joins_model_id_slot_and_extension() {
	assert_eq!(
		media_name(MODEL, "france", 2, "svg"),
		"learn-geography-france-2.svg"
	);
}

#[test]
fn picture_media_name_takes_extension_from_file() {
	assert_eq!(
		picture_media_name(MODEL, "western_sahara", &picture("picture-1.png", 1)),
		"learn-geography-western_sahara-1.png"
	);
}

#[test]
fn picture_media_name_without_extension_ends_with_dot() {
	assert_eq!(
		picture_media_name(MODEL, "france", &picture("picture-3", 3)),
		"learn-geography-france-3."
	);
}

#[test]
fn field_pair_holds_image_and_kind() {
	assert_eq!(
		picture_field_pair(MODEL, "france", 2, Some(&picture("picture-2.svg", 2))),
		[
			(
				"picture_2".to_owned(),
				"<img src=\"learn-geography-france-2.svg\">".to_owned()
			),
			("picture_kind_2".to_owned(), "flag".to_owned()),
		]
	);
}

#[test]
fn field_pair_without_picture_is_empty() {
	assert_eq!(
		picture_field_pair(MODEL, "france", 5, None),
		[
			("picture_5".to_owned(), String::new()),
			("picture_kind_5".to_owned(), String::new()),
		]
	);
}
