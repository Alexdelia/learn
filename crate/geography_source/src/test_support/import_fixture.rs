use std::fs;
use std::path::Path;

use outline::Feature;
use store::Store;
use tempfile::TempDir;
use transport::Transport;

use crate::error::Error;
use crate::import::import;
use crate::import_report::ImportReport;
use crate::pew::PEW;
use crate::pew_row::PewRow;
use crate::snapshot::{Snapshot, write_snapshot};
use crate::wikidata::WIKIDATA;
use crate::wikidata_row::WikidataRow;
use crate::world_bank::WORLD_BANK;
use crate::world_bank_row::WorldBankRow;

pub(crate) struct ImportFixture {
	directory: TempDir,
	store: Store,
}

impl ImportFixture {
	pub(crate) fn block_with_directory(&self, relative: &str) {
		fs::create_dir_all(self.directory.path().join(relative)).unwrap();
	}

	pub(crate) fn block_with_file(&self, relative: &str) {
		fs::write(self.directory.path().join(relative), b"").unwrap();
	}

	pub(crate) fn exists(&self, relative: &str) -> bool {
		self.directory.path().join(relative).exists()
	}

	pub(crate) fn item(&self, id: &str, text: &str) {
		self.store.write_item_text(id, text).unwrap();
	}

	pub(crate) fn new() -> Self {
		let directory = tempfile::tempdir().unwrap();
		let fixture = Self {
			store: Store::new(directory.path().to_path_buf()),
			directory,
		};
		fixture.wikidata(Vec::new());
		fixture.world_bank(Vec::new());
		fixture.pew(Vec::new());
		fixture
	}

	pub(crate) fn path(&self) -> &Path {
		self.directory.path()
	}

	pub(crate) fn pew(&self, row_list: Vec<PewRow>) {
		write_snapshot(&self.store, PEW, &snapshot(row_list)).unwrap();
	}

	pub(crate) fn read(&self, relative: &str) -> String {
		fs::read_to_string(self.directory.path().join(relative)).unwrap()
	}

	pub(crate) fn run(
		&self,
		feature_list: &[Feature],
		transport: &dyn Transport,
	) -> Result<ImportReport, Error> {
		import(&self.store, feature_list, transport)
	}

	pub(crate) const fn store(&self) -> &Store {
		&self.store
	}

	pub(crate) fn text(&self, id: &str) -> String {
		self.store.item_text(id).unwrap()
	}

	pub(crate) fn wikidata(&self, row_list: Vec<WikidataRow>) {
		write_snapshot(&self.store, WIKIDATA, &snapshot(row_list)).unwrap();
	}

	pub(crate) fn world_bank(&self, row_list: Vec<WorldBankRow>) {
		write_snapshot(&self.store, WORLD_BANK, &snapshot(row_list)).unwrap();
	}
}

fn snapshot<Row>(row_list: Vec<Row>) -> Snapshot<Row> {
	Snapshot {
		fetched: "2026-12-09".to_owned(),
		row_list,
		source: "https://example.org/".to_owned(),
	}
}
