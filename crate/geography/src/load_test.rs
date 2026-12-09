use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use store::Store;
use subject::{Error, Media};

use crate::load::load_all;

const MODEL: &str = "learn-geography";
const ITEM: &str = "id = \"france\"\nkind = \"country\"\nun = \"member\"\ntags = [\"europe\"]\n\n[name]\nofficial = \"France\"\n\n[[capital]]\ncity = \"Paris\"\nrole = \"official\"\n\n[recognition.count]\nvalue = 193\nyear = 2024\nsource = \"https://s\"\n\n[[picture]]\nslot = 1\nkind = \"flag\"\nfile = \"picture-1.svg\"\nsource = \"https://s\"\nauthor = \"A\"\nlicense = \"CC0\"\n";

fn repo(id: &str, text: &str) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	fs::create_dir_all(directory.path().join(id)).unwrap();
	fs::write(directory.path().join(id).join("item.toml"), text).unwrap();
	fs::write(directory.path().join(id).join("picture-1.svg"), "x").unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

#[test]
fn loads_valid_entry_into_view() {
	let (_directory, store) = repo("france", ITEM);

	let view_list = load_all(&store, MODEL).unwrap();

	assert_eq!(view_list.len(), 1);
	let view = &view_list[0];
	assert_eq!(view.id, "france");
	assert_eq!(view.tag_list, ["europe"]);
	assert_eq!(view.text, ITEM);
	assert_eq!(view.field["name"], "France");
	assert_eq!(view.field["caption_1"], "");
	assert_eq!(
		view.media_list,
		[Media {
			anki_name: "learn-geography-france-1.svg".to_owned(),
			path: "france/picture-1.svg".to_owned(),
		}]
	);
}

#[test]
fn invalid_entry_is_an_item_error() {
	let (_directory, store) = repo(
		"france",
		&ITEM.replace("official = \"France\"", "official = \"\""),
	);

	assert!(matches!(
		load_all(&store, MODEL),
		Err(Error::Item { id, message }) if id == "france" && message.contains("name.official")
	));
}

#[test]
fn inline_picture_array_is_an_item_error() {
	let text = format!(
		"picture = []\n{}",
		ITEM.split("[[picture]]").next().unwrap()
	);
	let (_directory, store) = repo("france", &text);

	assert!(matches!(
		load_all(&store, MODEL),
		Err(Error::Item { id, message }) if id == "france" && message.contains("picture")
	));
}

#[test]
fn unparsable_entry_is_an_item_error() {
	let (_directory, store) = repo("france", "id = [");

	assert!(matches!(
		load_all(&store, MODEL),
		Err(Error::Item { id, message }) if id == "france" && !message.is_empty()
	));
}

fn store_error_with_mode(relative: &str, mode: u32) -> Error {
	let (directory, store) = repo("france", ITEM);
	let path = directory.path().join(relative);
	fs::set_permissions(&path, Permissions::from_mode(mode)).unwrap();
	let error = load_all(&store, MODEL).unwrap_err();
	fs::set_permissions(&path, Permissions::from_mode(0o755)).unwrap();
	error
}

#[test]
fn unlistable_root_is_a_store_error() {
	assert!(matches!(store_error_with_mode("", 0o311), Error::Store(_)));
}

#[test]
fn unreadable_item_is_a_store_error() {
	assert!(matches!(
		store_error_with_mode("france/item.toml", 0o200),
		Error::Store(_)
	));
}

#[test]
fn unlistable_item_dir_is_a_store_error() {
	assert!(matches!(
		store_error_with_mode("france", 0o311),
		Error::Store(_)
	));
}

#[test]
fn outline_in_media_list() {
	let text = format!("{ITEM}\n[outline]\nfile = \"outline.svg\"\nsource = \"https://s\"\n");
	let (directory, store) = repo("france", &text);
	fs::write(directory.path().join("france/outline.svg"), "x").unwrap();

	let view_list = load_all(&store, MODEL).unwrap();

	assert_eq!(
		view_list[0].media_list,
		[
			Media {
				anki_name: "learn-geography-france-1.svg".to_owned(),
				path: "france/picture-1.svg".to_owned(),
			},
			Media {
				anki_name: "learn-geography-france-outline.svg".to_owned(),
				path: "france/outline.svg".to_owned(),
			},
		]
	);
}

#[test]
fn rank_missing_file_empty_field() {
	let (_directory, store) = repo("france", ITEM);

	let view_list = load_all(&store, MODEL).unwrap();

	assert_eq!(view_list[0].field["rank"], "");
}

#[test]
fn same_html_as_chemistry() {
	let (directory, store) = repo("france", ITEM);
	fs::write(
		directory.path().join("rank.tsv"),
		"id\tkind\tviews\trank\tfirst\tlast\n\
		denmark\tcountry\t10\t1\t2025-11-01\t2026-10-31\n\
		france\tcountry\t5\t2\t2025-11-01\t2026-10-31\n\
		greenland\tterritory\t50\t1\t2025-11-01\t2026-10-31\n",
	)
	.unwrap();

	let view_list = load_all(&store, MODEL).unwrap();

	assert_eq!(
		view_list[0].field["rank"],
		"<span class=\"least\">1</span><span class=\"of\">2</span><span class=\"views\">50%</span>"
	);
}

#[test]
fn malformed_rank_file_is_a_load_error() {
	let (directory, store) = repo("france", ITEM);
	fs::write(directory.path().join("rank.tsv"), "id\n").unwrap();

	assert!(matches!(
		load_all(&store, MODEL),
		Err(Error::Load(message)) if message.starts_with("rank.tsv")
	));
}
