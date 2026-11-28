use item::Kind;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Views {
	pub id: String,
	pub kind: Kind,
	pub views: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ranked {
	pub id: String,
	pub kind: Kind,
	pub rank: u16,
	pub views: u64,
}

#[must_use]
pub fn rank(mut view_list: Vec<Views>) -> Vec<Ranked> {
	view_list.sort_by(|left, right| {
		left.kind
			.cmp(&right.kind)
			.then(right.views.cmp(&left.views))
			.then_with(|| left.id.cmp(&right.id))
	});
	let mut previous_kind = None;
	let mut position: u16 = 0;
	view_list
		.into_iter()
		.map(|entry| {
			position = if previous_kind == Some(entry.kind) {
				position.saturating_add(1)
			} else {
				1
			};
			previous_kind = Some(entry.kind);
			Ranked {
				id: entry.id,
				kind: entry.kind,
				rank: position,
				views: entry.views,
			}
		})
		.collect()
}
