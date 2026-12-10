use crate::error::Error;
use crate::import_entry::Entry;
use crate::import_figure::{import_area, import_population};
use crate::import_religion::import_religion;
use crate::import_source::RowSource;
use crate::seed_once::seed_once;

pub(crate) fn import_field(entry: &mut Entry<'_>, source: &RowSource<'_>) -> Result<(), Error> {
	seed_once(entry, source.row);
	import_population(entry, source)?;
	import_area(entry, source)?;
	import_religion(entry, source);
	Ok(())
}
