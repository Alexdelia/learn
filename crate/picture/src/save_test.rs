use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use item::Store;

use crate::commons::Fetched;
use crate::error::Error;
use crate::save::save;

const ITEM: &str = "id = \"bromine\"\nkind = \"element\"\nname = \"Bromine\"\n\n[image]\nfile = \"image.png\"\ncaption = \"A vial\"\n";

fn fetched(extension: &str) -> Fetched {
	Fetched {
		bytes: vec![9, 9],
		extension: extension.to_owned(),
		source: "https://s".to_owned(),
		author: "Jane".to_owned(),
		license: "CC0".to_owned(),
	}
}

fn store_with(item_text: &str) -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let item_dir = directory.path().join("bromine");
	fs::create_dir_all(&item_dir).unwrap();
	fs::write(item_dir.join("item.toml"), item_text).unwrap();
	fs::write(item_dir.join("image.png"), [1]).unwrap();
	fs::write(item_dir.join("imagery.txt"), "keep").unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

#[test]
fn replaces_old_image() {
	let (directory, store) = store_with(ITEM);

	save(&store, "bromine", &fetched("jpg")).unwrap();

	let item_dir = directory.path().join("bromine");
	assert!(!item_dir.join("image.png").exists());
	assert_eq!(fs::read(item_dir.join("image.jpg")).unwrap(), vec![9, 9]);
	assert!(item_dir.join("imagery.txt").is_file());
}

#[test]
fn writes_attribution_keeps_caption() {
	let (directory, store) = store_with(ITEM);

	save(&store, "bromine", &fetched("jpg")).unwrap();

	let text = fs::read_to_string(directory.path().join("bromine/item.toml")).unwrap();
	assert!(text.contains("file = \"image.jpg\""));
	assert!(text.contains("caption = \"A vial\""));
	assert!(text.contains("author = \"Jane\""));
	assert!(text.contains("license = \"CC0\""));
	assert!(text.contains("source = \"https://s\""));
}

#[test]
fn item_missing_is_error() {
	let (_directory, store) = store_with(ITEM);

	assert_eq!(
		save(&store, "gold", &fetched("jpg")),
		Err(Error::Store(item::Error::NoItem("gold".to_owned())))
	);
}

#[test]
fn bad_item_text_is_store_error_and_leaves_image() {
	let (directory, store) = store_with("image = 3\n");

	let result = save(&store, "bromine", &fetched("jpg"));

	assert!(matches!(result, Err(Error::Store(_))));
	assert!(directory.path().join("bromine/image.png").is_file());
}

#[test]
fn unwritable_image_is_store_error() {
	let (directory, store) = store_with(ITEM);
	fs::create_dir_all(directory.path().join("bromine/image.jpg")).unwrap();

	assert!(matches!(
		save(&store, "bromine", &fetched("jpg")),
		Err(Error::Store(_))
	));
}

#[test]
fn unwritable_item_is_store_error() {
	let (directory, store) = store_with(ITEM);
	let item_file = directory.path().join("bromine/item.toml");
	fs::set_permissions(&item_file, Permissions::from_mode(0o444)).unwrap();

	assert!(matches!(
		save(&store, "bromine", &fetched("jpg")),
		Err(Error::Store(_))
	));
}

#[test]
fn same_extension_is_overwritten() {
	let (directory, store) = store_with(ITEM);

	save(&store, "bromine", &fetched("png")).unwrap();

	let item_dir = directory.path().join("bromine");
	assert_eq!(fs::read(item_dir.join("image.png")).unwrap(), vec![9, 9]);
}

#[test]
fn unreadable_item_is_store_error_not_missing() {
	let (directory, store) = store_with(ITEM);
	let item_file = directory.path().join("bromine/item.toml");
	fs::remove_file(&item_file).unwrap();
	fs::create_dir_all(&item_file).unwrap();

	assert!(matches!(
		save(&store, "bromine", &fetched("jpg")),
		Err(Error::Store(_))
	));
}

#[test]
fn unlistable_item_dir_is_store_error() {
	let (directory, store) = store_with(ITEM);
	let item_dir = directory.path().join("bromine");
	fs::set_permissions(&item_dir, Permissions::from_mode(0o300)).unwrap();

	let result = save(&store, "bromine", &fetched("jpg"));

	fs::set_permissions(&item_dir, Permissions::from_mode(0o755)).unwrap();
	assert!(matches!(result, Err(Error::Store(_))));
}

#[test]
fn unremovable_old_image_is_store_error() {
	let (directory, store) = store_with(ITEM);
	let item_dir = directory.path().join("bromine");
	fs::write(item_dir.join("image.jpg"), [0]).unwrap();
	fs::set_permissions(&item_dir, Permissions::from_mode(0o555)).unwrap();

	let result = save(&store, "bromine", &fetched("jpg"));

	fs::set_permissions(&item_dir, Permissions::from_mode(0o755)).unwrap();
	assert!(matches!(result, Err(Error::Store(_))));
	assert_eq!(fs::read(item_dir.join("image.jpg")).unwrap(), vec![9, 9]);
}

#[test]
fn invalid_utf8_item_is_error_and_nothing_written() {
	let (directory, store) = store_with(ITEM);
	let item_dir = directory.path().join("bromine");
	fs::write(item_dir.join("item.toml"), [0xff, 0xfe]).unwrap();

	let result = save(&store, "bromine", &fetched("jpg"));

	assert_eq!(
		result,
		Err(Error::Store(item::Error::Decode {
			path: item_dir.join("item.toml")
		}))
	);
	assert!(!item_dir.join("image.jpg").exists());
	assert_eq!(
		fs::read(item_dir.join("item.toml")).unwrap(),
		vec![0xff, 0xfe]
	);
}
