use item::{Picture, PictureKind};

use crate::media::{media_name, picture_media_name};

const MODEL: &str = "learn-geography";

fn picture(file: &str, slot: u8) -> Picture {
	Picture {
		author: String::new(),
		caption: String::new(),
		file: file.to_owned(),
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
