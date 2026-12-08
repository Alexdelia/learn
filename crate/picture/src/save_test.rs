use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use item::{PictureKind, parse_item};
use store::Store;

use crate::commons::Fetched;
use crate::error::Error;
use crate::save::save;

const ITEM: &str = "id = \"bromine\"\nkind = \"element\"\nname = \"Bromine\"\nhook = \"h\"\n\n[[picture]]\nslot = 2\nkind = \"use\"\nfile = \"picture-2.png\"\ncaption = \"A vial\"\n";

fn fetched(extension: &str) -> Fetched {
	Fetched {
		bytes: vec![9, 9],
		extension: extension.to_owned(),
		source: "https://s".to_owned(),
		author: "Jane".to_owned(),
		license: "CC0".to_owned(),
		original: None,
		drawn_height: None,
	}
}

fn save_slot_2(store: &Store, id: &str, extension: &str) -> Result<String, Error> {
	save(store, id, 2, PictureKind::Nature, &fetched(extension))
}

fn store_with(item_text: &str) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let item_dir = directory.path().join("bromine");
	fs::create_dir_all(&item_dir).unwrap();
	fs::write(item_dir.join("item.toml"), item_text).unwrap();
	fs::write(item_dir.join("picture-2.png"), [1]).unwrap();
	fs::write(item_dir.join("picture-1.jpg"), [2]).unwrap();
	fs::write(item_dir.join("picture-20.png"), [3]).unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

#[test]
fn save_writes_slot_file_and_entry() {
	let (directory, store) = store_with(ITEM);

	let file = save_slot_2(&store, "bromine", "jpg").unwrap();

	assert_eq!(file, "picture-2.jpg");
	let item_dir = directory.path().join("bromine");
	assert_eq!(
		fs::read(item_dir.join("picture-2.jpg")).unwrap(),
		vec![9, 9]
	);
	let text = fs::read_to_string(item_dir.join("item.toml")).unwrap();
	let item = parse_item(&text).unwrap();
	let picture = item.picture(2).unwrap();
	assert_eq!(picture.kind, PictureKind::Nature);
	assert_eq!(picture.file, "picture-2.jpg");
	assert_eq!(picture.caption, "A vial");
	assert_eq!(picture.author, "Jane");
	assert_eq!(picture.license, "CC0");
	assert_eq!(picture.source, "https://s");
}

#[test]
fn save_replaces_only_its_slot() {
	let (directory, store) = store_with(ITEM);

	let _file = save_slot_2(&store, "bromine", "jpg").unwrap();

	let item_dir = directory.path().join("bromine");
	assert!(!item_dir.join("picture-2.png").exists());
	assert_eq!(fs::read(item_dir.join("picture-1.jpg")).unwrap(), vec![2]);
	assert_eq!(fs::read(item_dir.join("picture-20.png")).unwrap(), vec![3]);
}

#[test]
fn save_adds_new_slot() {
	let (directory, store) = store_with(ITEM);

	let file = save(&store, "bromine", 4, PictureKind::Pure, &fetched("jpg")).unwrap();

	assert_eq!(file, "picture-4.jpg");
	let text = fs::read_to_string(directory.path().join("bromine/item.toml")).unwrap();
	let item = parse_item(&text).unwrap();
	assert_eq!(item.picture(2).unwrap().file, "picture-2.png");
	assert_eq!(item.picture(4).unwrap().kind, PictureKind::Pure);
	assert_eq!(item.picture(4).unwrap().caption, "");
}

#[test]
fn item_missing_is_error() {
	let (_directory, store) = store_with(ITEM);

	assert_eq!(
		save_slot_2(&store, "gold", "jpg"),
		Err(Error::Store(store::Error::NoItem("gold".to_owned())))
	);
}

#[test]
fn bad_item_text_is_item_error_and_leaves_picture() {
	let (directory, store) = store_with("picture = 3\n");

	let result = save_slot_2(&store, "bromine", "jpg");

	assert!(matches!(result, Err(Error::Item(_))));
	assert!(directory.path().join("bromine/picture-2.png").is_file());
}

#[test]
fn unwritable_picture_is_store_error() {
	let (directory, store) = store_with(ITEM);
	fs::create_dir_all(directory.path().join("bromine/picture-2.jpg")).unwrap();

	assert!(matches!(
		save_slot_2(&store, "bromine", "jpg"),
		Err(Error::Store(_))
	));
}

#[test]
fn unwritable_item_is_store_error() {
	let (directory, store) = store_with(ITEM);
	let item_file = directory.path().join("bromine/item.toml");
	fs::set_permissions(&item_file, Permissions::from_mode(0o444)).unwrap();

	assert!(matches!(
		save_slot_2(&store, "bromine", "jpg"),
		Err(Error::Store(_))
	));
}

#[test]
fn same_extension_is_overwritten() {
	let (directory, store) = store_with(ITEM);

	let _file = save_slot_2(&store, "bromine", "png").unwrap();

	let item_dir = directory.path().join("bromine");
	assert_eq!(
		fs::read(item_dir.join("picture-2.png")).unwrap(),
		vec![9, 9]
	);
}

#[test]
fn unreadable_item_is_store_error_not_missing() {
	let (directory, store) = store_with(ITEM);
	let item_file = directory.path().join("bromine/item.toml");
	fs::remove_file(&item_file).unwrap();
	fs::create_dir_all(&item_file).unwrap();

	assert!(matches!(
		save_slot_2(&store, "bromine", "jpg"),
		Err(Error::Store(_))
	));
}

#[test]
fn unlistable_item_dir_is_store_error() {
	let (directory, store) = store_with(ITEM);
	let item_dir = directory.path().join("bromine");
	fs::set_permissions(&item_dir, Permissions::from_mode(0o300)).unwrap();

	let result = save_slot_2(&store, "bromine", "jpg");

	fs::set_permissions(&item_dir, Permissions::from_mode(0o755)).unwrap();
	assert!(matches!(result, Err(Error::Store(_))));
}

#[test]
fn unremovable_old_picture_is_store_error() {
	let (directory, store) = store_with(ITEM);
	let item_dir = directory.path().join("bromine");
	fs::write(item_dir.join("picture-2.jpg"), [0]).unwrap();
	fs::set_permissions(&item_dir, Permissions::from_mode(0o555)).unwrap();

	let result = save_slot_2(&store, "bromine", "jpg");

	fs::set_permissions(&item_dir, Permissions::from_mode(0o755)).unwrap();
	assert!(matches!(result, Err(Error::Store(_))));
	assert_eq!(
		fs::read(item_dir.join("picture-2.jpg")).unwrap(),
		vec![9, 9]
	);
}

#[test]
fn invalid_utf8_item_is_error_and_nothing_written() {
	let (directory, store) = store_with(ITEM);
	let item_dir = directory.path().join("bromine");
	fs::write(item_dir.join("item.toml"), [0xff, 0xfe]).unwrap();

	let result = save_slot_2(&store, "bromine", "jpg");

	assert_eq!(
		result,
		Err(Error::Store(store::Error::Decode {
			path: item_dir.join("item.toml")
		}))
	);
	assert!(!item_dir.join("picture-2.jpg").exists());
	assert_eq!(
		fs::read(item_dir.join("item.toml")).unwrap(),
		vec![0xff, 0xfe]
	);
}
