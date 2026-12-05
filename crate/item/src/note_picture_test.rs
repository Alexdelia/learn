extern crate alloc;

use alloc::collections::BTreeMap;

use crate::note_picture::{NotePicture, note_picture_list};

fn field(entry_list: &[(&str, &str)]) -> BTreeMap<String, String> {
	entry_list
		.iter()
		.map(|&(key, value)| (key.to_owned(), value.to_owned()))
		.collect()
}

#[test]
fn lists_each_filled_slot_with_its_media_name() {
	let picture_list = note_picture_list(&field(&[
		("picture_1", "<img src=\"phone.JPEG\">"),
		("picture_2", " "),
		("picture_3", "<img alt=\"x\" src='lab.png'>"),
	]))
	.unwrap();

	assert_eq!(
		picture_list,
		[
			NotePicture {
				file: "picture-1.jpg".to_owned(),
				slot: 1,
				source: "phone.JPEG".to_owned(),
			},
			NotePicture {
				file: "picture-3.png".to_owned(),
				slot: 3,
				source: "lab.png".to_owned(),
			},
		]
	);
}

#[test]
fn picture_without_image_is_error() {
	for html in [
		"a photo",
		"<img src=phone.jpg>",
		"<img src=\"\">",
		"<img src=\"phone.jpg>",
	] {
		let error = note_picture_list(&field(&[("picture_2", html)])).unwrap_err();

		assert_eq!(
			error.to_string(),
			"picture_2: no <img src=\"...\">",
			"{html}"
		);
	}
}

#[test]
fn picture_without_extension_is_error() {
	let error = note_picture_list(&field(&[("picture_1", "<img src=\"phone\">")])).unwrap_err();

	assert_eq!(error.to_string(), "picture_1: phone has no extension");
}
