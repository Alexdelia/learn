use item::{Picture, PictureKind};

use crate::media::Media;
use crate::picture_media_list::picture_media_list;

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
fn each_picture_maps_to_its_anki_name_and_repo_path() {
	assert_eq!(
		picture_media_list(
			"learn-geography",
			"france",
			&[picture("picture-1.svg", 1), picture("picture-4.png", 4)]
		),
		[
			Media {
				anki_name: "learn-geography-france-1.svg".to_owned(),
				path: "france/picture-1.svg".to_owned(),
			},
			Media {
				anki_name: "learn-geography-france-4.png".to_owned(),
				path: "france/picture-4.png".to_owned(),
			},
		]
	);
}

#[test]
fn no_picture_is_no_media() {
	assert_eq!(picture_media_list("learn-geography", "france", &[]), []);
}
