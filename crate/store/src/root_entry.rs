#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RootEntryKind {
	File,
	Folder,
	Item,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RootEntry {
	pub kind: RootEntryKind,
	pub name: String,
}
