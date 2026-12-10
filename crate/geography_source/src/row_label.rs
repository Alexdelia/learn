use crate::wikidata_row::WikidataRow;

pub(crate) fn row_label(row: &WikidataRow) -> &str {
	row.label.as_deref().unwrap_or(&row.alpha_2)
}
