use crate::ranking::{Views, rank};

fn views(id: &str, kind: &str, views: u64) -> Views {
	Views {
		id: id.to_owned(),
		kind: kind.to_owned(),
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
		views("iron", "element", 10),
		views("bronze", "alloy", 5),
		views("gold", "element", 30),
		views("steel", "alloy", 50),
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
		views("zinc", "element", 7),
		views("argon", "element", 7),
	]);

	assert_eq!(result, [("argon".to_owned(), 1), ("zinc".to_owned(), 2)]);
}

#[test]
fn ranks_per_text_kind() {
	let result = summary(vec![
		views("france", "country", 50),
		views("guam", "territory", 5),
		views("china", "country", 90),
		views("nato", "movement", 9),
	]);

	assert_eq!(
		result,
		[
			("china".to_owned(), 1),
			("france".to_owned(), 2),
			("guam".to_owned(), 1),
			("nato".to_owned(), 1),
		]
	);
}
