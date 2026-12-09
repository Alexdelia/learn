#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Views {
	pub id: String,
	pub kind: String,
	pub views: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ranked {
	pub id: String,
	pub kind: String,
	pub rank: u16,
	pub views: u64,
}

#[must_use]
pub fn rank(view_list: Vec<Views>) -> Vec<Ranked> {
	let kind_order = first_appearance(&view_list);
	let mut indexed: Vec<(usize, Views)> = view_list
		.into_iter()
		.map(|entry| (kind_index(&kind_order, &entry.kind), entry))
		.collect();
	indexed.sort_by(|left, right| {
		left.0
			.cmp(&right.0)
			.then(right.1.views.cmp(&left.1.views))
			.then_with(|| left.1.id.cmp(&right.1.id))
	});
	let mut previous_kind = None;
	let mut position: u16 = 0;
	indexed
		.into_iter()
		.map(|(kind, entry)| {
			position = if previous_kind == Some(kind) {
				position.saturating_add(1)
			} else {
				1
			};
			previous_kind = Some(kind);
			Ranked {
				id: entry.id,
				kind: entry.kind,
				rank: position,
				views: entry.views,
			}
		})
		.collect()
}

fn first_appearance(view_list: &[Views]) -> Vec<String> {
	let mut kind_order: Vec<String> = Vec::new();
	for entry in view_list {
		if !kind_order.contains(&entry.kind) {
			kind_order.push(entry.kind.clone());
		}
	}
	kind_order
}

fn kind_index(kind_order: &[String], kind: &str) -> usize {
	kind_order
		.iter()
		.position(|known| known == kind)
		.unwrap_or_default()
}
