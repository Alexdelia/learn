use item::Kind;

use crate::ranking::{Views, rank};

fn views(id: &str, kind: Kind, views: u64) -> Views {
	Views {
		id: id.to_owned(),
		kind,
		views,
	}
}

fn summary(view_list: Vec<Views>) -> Vec<(String, u16)> {
	rank(view_list)
		.into_iter()
		.map(|ranked| (ranked.id, ranked.rank))
		.collect()
}

#[test]
fn ranks_within_kind() {
	let result = summary(vec![
		views("bronze", Kind::Alloy, 5),
		views("iron", Kind::Element, 10),
		views("gold", Kind::Element, 30),
		views("steel", Kind::Alloy, 50),
	]);

	assert_eq!(
		result,
		[
			("gold".to_owned(), 1),
			("iron".to_owned(), 2),
			("steel".to_owned(), 1),
			("bronze".to_owned(), 2),
		]
	);
}

#[test]
fn tie_broken_by_id() {
	let result = summary(vec![
		views("zinc", Kind::Element, 7),
		views("argon", Kind::Element, 7),
	]);

	assert_eq!(result, [("argon".to_owned(), 1), ("zinc".to_owned(), 2)]);
}
