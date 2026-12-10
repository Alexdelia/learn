use outline::Feature;
use store::Store;
use transport::Transport;

use crate::entry_map::{attach_row_list, load_entry_map};
use crate::error::Error;
use crate::import_ambiguous::{ambiguous_list, write_ambiguous};
use crate::import_field::import_field;
use crate::import_flag::import_flag;
use crate::import_outline::import_outline;
use crate::import_report::ImportReport;
use crate::import_source::read_source;
use crate::import_world_rank::import_world_rank;
use crate::import_write::write_entry_map;

pub fn import(
	store: &Store,
	feature_list: &[Feature],
	transport: &dyn Transport,
) -> Result<ImportReport, Error> {
	let source = read_source(store)?;
	let mut entry_map = load_entry_map(store)?;
	attach_row_list(&mut entry_map, &source.wikidata.row_list)?;
	for entry in entry_map.values_mut() {
		if let Some(row) = entry.row {
			import_field(entry, &source.row_source(row))?;
		}
	}
	import_world_rank(&mut entry_map)?;
	let outline_missing = import_outline(store, &mut entry_map, feature_list)?;
	let written = write_entry_map(store, &entry_map)?;
	let flag = import_flag(store, transport, &entry_map);
	let ambiguous = ambiguous_list(&entry_map);
	write_ambiguous(store, &ambiguous)?;
	Ok(ImportReport {
		ambiguous,
		created: written.created_list,
		flag_failed: flag.failed_list,
		flag_missing: flag.missing_list,
		outline_missing,
		refreshed: written.refreshed_list,
	})
}
