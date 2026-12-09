use store::Store;

pub fn rank_entry_list(store: &Store) -> Result<Vec<rank::Entry>, item::Error> {
	Ok(item::read_index(store)?
		.into_iter()
		.map(|entry| rank::Entry {
			id: entry.id,
			kind: entry.kind.to_string(),
			wikipedia: entry.wikipedia,
		})
		.collect())
}
