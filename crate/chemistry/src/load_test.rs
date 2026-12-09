use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use store::Store;
use subject::{Error, ItemView, Media};

use crate::load::load_all;

const INDEX: &str = "id\tkind\tname\tsymbol\tnumber\twikipedia\n\
	gold\telement\tGold\tAu\t79\tGold\n\
	iron\telement\tIron\tFe\t26\tIron\n";

const RANK: &str = "id\tkind\tviews\trank\tfirst\tlast\n\
	gold\telement\t10\t1\t2025-11-01\t2026-10-31\n\
	iron\telement\t5\t2\t2025-11-01\t2026-10-31\n";

const MODEL: &str = "learn-chemistry";

fn item_text(id: &str, name: &str, symbol: &str, number: u16) -> String {
	format!(
		"hook = \"hook of {symbol}\"\nid = \"{id}\"\nkind = \"element\"\nname = \"{name}\"\nnumber = {number}\nsources = [\"https://example.org\"]\nsymbol = \"{symbol}\"\ntags = [\"metal\"]\n\n[[picture]]\nauthor = \"A\"\ncaption = \"Cap\"\nfile = \"picture-1.jpg\"\nkind = \"nature\"\nlicense = \"CC0\"\nslot = 1\nsource = \"https://example.org/i\"\n"
	)
}

fn repo() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let root = directory.path();
	fs::write(root.join("index.tsv"), INDEX).unwrap();
	fs::write(root.join("rank.tsv"), RANK).unwrap();
	for (id, name, symbol, number) in [("gold", "Gold", "Au", 79), ("iron", "Iron", "Fe", 26)] {
		fs::create_dir_all(root.join(id)).unwrap();
		fs::write(
			root.join(id).join("item.toml"),
			item_text(id, name, symbol, number),
		)
		.unwrap();
		fs::write(root.join(id).join("picture-1.jpg"), id).unwrap();
	}
	let store = Store::new(root.to_path_buf());
	(directory, store)
}

fn view_of(view_list: &[ItemView], id: &str) -> ItemView {
	view_list.iter().find(|view| view.id == id).unwrap().clone()
}

fn with_mode<T>(path: &Path, mode: u32, action: impl FnOnce() -> T) -> T {
	fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
	let outcome = action();
	fs::set_permissions(path, Permissions::from_mode(0o755)).unwrap();
	outcome
}

#[test]
fn view_has_rank_field_and_media() {
	let (_directory, store) = repo();

	let view = view_of(&load_all(&store, MODEL).unwrap(), "iron");

	assert_eq!(
		view.field["rank"],
		"<span class=\"least\">1</span><span class=\"of\">2</span><span class=\"views\">50%</span>"
	);
	assert_eq!(
		view.media_list,
		[Media {
			anki_name: "learn-chemistry-iron-1.jpg".to_owned(),
			path: "iron/picture-1.jpg".to_owned(),
		}]
	);
}

#[test]
fn view_carries_id_tag_text_and_fields() {
	let (_directory, store) = repo();

	let view_list = load_all(&store, MODEL).unwrap();

	let id_list: Vec<&str> = view_list.iter().map(|view| view.id.as_str()).collect();
	assert_eq!(id_list, ["gold", "iron"]);
	let gold = view_of(&view_list, "gold");
	assert_eq!(gold.tag_list, ["metal"]);
	assert_eq!(gold.text, item_text("gold", "Gold", "Au", 79));
	assert_eq!(gold.field["name"], "Gold");
	assert_eq!(gold.field["symbol"], "Au");
	assert_eq!(gold.field["number"], "79");
	assert_eq!(
		gold.field["picture_1"],
		"<img src=\"learn-chemistry-gold-1.jpg\">"
	);
}

#[test]
fn missing_rank_file_gives_empty_rank() {
	let (_directory, store) = repo();
	store.remove("rank.tsv").unwrap();

	let view = view_of(&load_all(&store, MODEL).unwrap(), "gold");

	assert_eq!(view.field["rank"], "");
}

#[test]
fn invalid_rank_file_is_load_error() {
	let (directory, store) = repo();
	fs::write(directory.path().join("rank.tsv"), "wrong\n").unwrap();

	let error = load_all(&store, MODEL).unwrap_err();

	assert!(matches!(error, Error::Load(_)), "{error}");
}

#[test]
fn unreadable_rank_file_is_load_error() {
	let (directory, store) = repo();
	fs::remove_file(directory.path().join("rank.tsv")).unwrap();
	fs::create_dir_all(directory.path().join("rank.tsv")).unwrap();

	let error = load_all(&store, MODEL).unwrap_err();

	assert!(matches!(error, Error::Load(_)), "{error}");
}

#[test]
fn invalid_item_is_item_error() {
	let (directory, store) = repo();
	fs::write(
		directory.path().join("gold/item.toml"),
		item_text("gold", "Gold", "Au", 79).replace("id = \"gold\"", "id = \"other\""),
	)
	.unwrap();

	assert_eq!(
		load_all(&store, MODEL).unwrap_err(),
		Error::Item {
			id: "gold".to_owned(),
			message: "id differs from its directory name, id is not in index.tsv".to_owned(),
		}
	);
}

#[test]
fn unparsable_item_is_item_error_naming_its_id() {
	let (directory, store) = repo();
	fs::write(
		directory.path().join("gold/item.toml"),
		item_text("gold", "Gold", "Au", 79).replace("hook = \"hook of Au\"\n", ""),
	)
	.unwrap();

	let error = load_all(&store, MODEL).unwrap_err();

	assert!(matches!(&error, Error::Item { id, message: _message } if id == "gold"));
	assert!(error.to_string().starts_with("gold: "));
	assert!(error.to_string().contains("hook"));
}

#[test]
fn item_missing_from_index_is_item_error() {
	let (directory, store) = repo();
	fs::write(
		directory.path().join("index.tsv"),
		"id\tkind\tname\tsymbol\tnumber\twikipedia\niron\telement\tIron\tFe\t26\tIron\n",
	)
	.unwrap();

	assert_eq!(
		load_all(&store, MODEL).unwrap_err(),
		Error::Item {
			id: "gold".to_owned(),
			message: "id is not in index.tsv".to_owned(),
		}
	);
}

#[test]
fn inline_picture_array_is_item_error() {
	let (directory, store) = repo();
	fs::write(
		directory.path().join("gold/item.toml"),
		item_text("gold", "Gold", "Au", 79).replace(
			"\n[[picture]]\nauthor = \"A\"\ncaption = \"Cap\"\nfile = \"picture-1.jpg\"\nkind = \"nature\"\nlicense = \"CC0\"\nslot = 1\nsource = \"https://example.org/i\"\n",
			"picture = [{ author = \"A\", caption = \"Cap\", file = \"picture-1.jpg\", kind = \"nature\", license = \"CC0\", slot = 1, source = \"https://example.org/i\" }]\n",
		),
	)
	.unwrap();

	assert_eq!(
		load_all(&store, MODEL).unwrap_err(),
		Error::Item {
			id: "gold".to_owned(),
			message: "picture must be written as [[picture]] tables".to_owned(),
		}
	);
}

#[test]
fn bad_index_is_parse_error() {
	let (directory, store) = repo();
	fs::write(directory.path().join("index.tsv"), "nope\n").unwrap();

	let error = load_all(&store, MODEL).unwrap_err();

	assert!(matches!(&error, Error::Parse { file, message: _message } if file == "index.tsv"));
}

#[test]
fn missing_index_is_store_error() {
	let (directory, store) = repo();
	fs::remove_file(directory.path().join("index.tsv")).unwrap();

	assert!(matches!(
		load_all(&store, MODEL).unwrap_err(),
		Error::Store(_)
	));
}

#[test]
fn unlistable_root_is_store_error() {
	let (directory, store) = repo();

	let error = with_mode(directory.path(), 0o311, || {
		load_all(&store, MODEL).unwrap_err()
	});

	assert!(matches!(error, Error::Store(_)), "{error}");
}

#[test]
fn unreadable_item_is_store_error() {
	let (directory, store) = repo();

	let error = with_mode(&directory.path().join("gold/item.toml"), 0o200, || {
		load_all(&store, MODEL).unwrap_err()
	});

	assert!(matches!(error, Error::Store(_)), "{error}");
}

#[test]
fn unlistable_item_dir_is_store_error() {
	let (directory, store) = repo();

	let error = with_mode(&directory.path().join("gold"), 0o311, || {
		load_all(&store, MODEL).unwrap_err()
	});

	assert!(matches!(error, Error::Store(_)), "{error}");
}

#[test]
fn picture_path_holding_a_directory_is_item_error() {
	let (directory, store) = repo();
	fs::remove_file(directory.path().join("gold/picture-1.jpg")).unwrap();
	fs::create_dir_all(directory.path().join("gold/picture-1.jpg")).unwrap();

	assert_eq!(
		load_all(&store, MODEL).unwrap_err(),
		Error::Item {
			id: "gold".to_owned(),
			message: "picture 1 file is missing".to_owned(),
		}
	);
}

#[test]
fn every_real_item_is_valid() {
	let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../chemistry");

	assert_eq!(load_all(&Store::new(root), MODEL).err(), None);
}
