use subject::Media;

use crate::outline::Outline;
use crate::outline_media::{outline_media_list, outline_media_name};

fn outline(file: &str) -> Outline {
	Outline {
		file: file.to_owned(),
		source: "https://s".to_owned(),
	}
}

#[test]
fn media_name_keeps_the_file_extension() {
	assert_eq!(
		outline_media_name("learn-geography", "fiji", &outline("outline.png")),
		"learn-geography-fiji-outline.png"
	);
}

#[test]
fn media_list_holds_the_outline_file() {
	assert_eq!(
		outline_media_list("learn-geography", "fiji", Some(&outline("outline.svg"))),
		[Media {
			anki_name: "learn-geography-fiji-outline.svg".to_owned(),
			path: "fiji/outline.svg".to_owned(),
		}]
	);
}

#[test]
fn media_list_is_empty_without_outline() {
	assert_eq!(outline_media_list("learn-geography", "kurdistan", None), []);
}
