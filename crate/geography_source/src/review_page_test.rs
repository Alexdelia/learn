use std::fs;
use std::path::Path;

use geography::Item;
use store::Store;

use crate::error::Error;
use crate::review_page::{REVIEW_FILE, review_page};

const FRANCE_PICTURE: &str = r#"
[[picture]]
slot = 1
kind = "flag"
file = "picture-1.svg"

[[picture]]
slot = 2
kind = "map"
file = "picture-2.png"
framing = "region"

[[picture]]
slot = 3
kind = "landmark"
file = "picture-3.jpg"
caption = "Eiffel Tower"
description = "iron lattice < 330 m & lit at night"
"#;

fn write_item(root: &Path, id: &str, extra: &str) {
	let text = format!(
		"id = \"{id}\"\nkind = \"country\"\nun = \"member\"\n\n[name]\nofficial = \"Name of {id}\"\n\n[area]\nvalue = 5436\nyear = 2024\n{extra}"
	);
	fs::create_dir_all(root.join(id)).unwrap();
	fs::write(root.join(id).join("item.toml"), text).unwrap();
}

fn no_warning(_item: &Item) -> Vec<String> {
	Vec::new()
}

fn page(root: &Path, selected: &[&str], warn: &dyn Fn(&Item) -> Vec<String>) -> String {
	let id_list: Vec<String> = selected.iter().map(ToString::to_string).collect();
	review_page(&Store::new(root.to_path_buf()), &id_list, warn).unwrap()
}

#[test]
fn entry_shows_warning() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france", FRANCE_PICTURE);
	let warn = |item: &Item| vec![format!("small area on {}", item.id)];

	let html = page(directory.path(), &[], &warn);

	assert!(html.contains("<li class=\"warning\">small area on france</li>"));
}

#[test]
fn entry_without_warning_shows_none() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france", FRANCE_PICTURE);

	let html = page(directory.path(), &[], &no_warning);

	assert!(!html.contains("class=\"warning\""));
}

#[test]
fn entry_shows_id_name_area_and_framing() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france", FRANCE_PICTURE);

	let html = page(directory.path(), &[], &no_warning);

	assert!(html.contains("<h2>france</h2>"));
	assert!(html.contains("Name of france"));
	assert!(html.contains("5436.0 km2 (2024)"));
	assert!(html.contains("framing: region"));
}

#[test]
fn entry_without_map_framing_or_area_says_none() {
	let directory = tempfile::tempdir().unwrap();
	let text = "id = \"x\"\nkind = \"country\"\nun = \"member\"\n\n[name]\nofficial = \"X\"\n";
	fs::create_dir_all(directory.path().join("x")).unwrap();
	fs::write(directory.path().join("x/item.toml"), text).unwrap();

	let html = page(directory.path(), &[], &no_warning);

	assert!(html.contains("framing: none"));
	assert!(html.contains("area: none"));
}

#[test]
fn flag_and_map_link_back_to_entry_files() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france", FRANCE_PICTURE);

	let html = page(directory.path(), &[], &no_warning);

	assert!(html.contains("src=\"../geography/france/picture-1.svg\""));
	assert!(html.contains("src=\"../geography/france/picture-2.png\""));
}

#[test]
fn memorable_shows_label_and_description() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france", FRANCE_PICTURE);

	let html = page(directory.path(), &[], &no_warning);

	assert!(html.contains("src=\"../geography/france/picture-3.jpg\""));
	assert!(html.contains("Eiffel Tower"));
	assert!(html.contains("iron lattice"));
}

#[test]
fn outline_shown_only_when_file_exists() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france", FRANCE_PICTURE);
	write_item(directory.path(), "spain", "");
	fs::write(directory.path().join("france/outline.svg"), "<svg/>").unwrap();

	let html = page(directory.path(), &[], &no_warning);

	assert!(html.contains("src=\"../geography/france/outline.svg\""));
	assert!(!html.contains("spain/outline.svg"));
}

#[test]
fn ids_filter_entries() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france", FRANCE_PICTURE);
	write_item(directory.path(), "spain", "");

	let html = page(directory.path(), &["spain"], &no_warning);

	assert!(html.contains("<h2>spain</h2>"));
	assert!(!html.contains("<h2>france</h2>"));
}

#[test]
fn no_filter_lists_every_entry() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france", "");
	write_item(directory.path(), "spain", "");

	let html = page(directory.path(), &[], &no_warning);

	assert!(html.contains("<h2>france</h2>"));
	assert!(html.contains("<h2>spain</h2>"));
}

#[test]
fn html_escapes_text() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france", FRANCE_PICTURE);
	let warn = |_item: &Item| vec!["<script>".to_owned()];

	let html = page(directory.path(), &[], &warn);

	assert!(html.contains("iron lattice &lt; 330 m &amp; lit at night"));
	assert!(!html.contains("iron lattice <"));
	assert!(html.contains("&lt;script&gt;"));
}

#[test]
fn page_is_static_without_comment() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france", FRANCE_PICTURE);

	let html = page(directory.path(), &[], &no_warning);

	assert!(html.starts_with("<!doctype html>"));
	assert!(!html.contains("<script"));
	assert!(!html.contains("<!--"));
	assert_eq!(REVIEW_FILE, ".cache/geography-review.html");
}

#[test]
fn unknown_id_is_error() {
	let directory = tempfile::tempdir().unwrap();
	let id_list = vec!["nowhere".to_owned()];

	let error = review_page(
		&Store::new(directory.path().to_path_buf()),
		&id_list,
		&no_warning,
	)
	.unwrap_err();

	assert_eq!(error, Error::Review("no entry nowhere".to_owned()));
}

#[test]
fn path_like_id_is_error() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france", "");
	let id_list = vec!["../france".to_owned()];

	let error = review_page(
		&Store::new(directory.path().to_path_buf()),
		&id_list,
		&no_warning,
	)
	.unwrap_err();

	assert_eq!(error, Error::Review("no entry ../france".to_owned()));
}

#[test]
fn repeated_id_rendered_once() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france", "");

	let html = page(directory.path(), &["france", "france"], &no_warning);

	assert_eq!(html.matches("<h2>france</h2>").count(), 1);
}

#[test]
fn bad_item_is_review_error() {
	let directory = tempfile::tempdir().unwrap();
	fs::create_dir_all(directory.path().join("bad")).unwrap();
	fs::write(directory.path().join("bad/item.toml"), "id = 3").unwrap();

	let error = review_page(
		&Store::new(directory.path().to_path_buf()),
		&[],
		&no_warning,
	)
	.unwrap_err();

	assert!(matches!(error, Error::Review(_)));
}

#[test]
fn unreadable_outline_is_store_error() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france", "");
	fs::create_dir_all(directory.path().join("france/outline.svg")).unwrap();

	let error = review_page(
		&Store::new(directory.path().to_path_buf()),
		&[],
		&no_warning,
	)
	.unwrap_err();

	assert!(matches!(error, Error::Store(_)));
}

#[test]
fn flag_map_and_outline_show_label() {
	let directory = tempfile::tempdir().unwrap();
	write_item(directory.path(), "france", FRANCE_PICTURE);
	fs::write(directory.path().join("france/outline.svg"), "<svg/>").unwrap();

	let html = page(directory.path(), &[], &no_warning);

	for label in ["flag", "map", "outline"] {
		assert!(html.contains(&format!("<figcaption>{label}</figcaption>")));
	}
}

#[test]
fn undecodable_item_is_store_error() {
	let directory = tempfile::tempdir().unwrap();
	fs::create_dir_all(directory.path().join("bad")).unwrap();
	fs::write(directory.path().join("bad/item.toml"), [0xff, 0xfe]).unwrap();

	let error = review_page(
		&Store::new(directory.path().to_path_buf()),
		&[],
		&no_warning,
	)
	.unwrap_err();

	assert!(matches!(error, Error::Store(_)));
}

#[test]
fn unlistable_root_is_store_error() {
	let directory = tempfile::tempdir().unwrap();
	let file = directory.path().join("file");
	fs::write(&file, b"").unwrap();

	let error = review_page(&Store::new(file), &[], &no_warning).unwrap_err();

	assert!(matches!(error, Error::Store(_)));
}
