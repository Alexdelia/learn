use anki::{Collection as _, Review};

use crate::collection::FakeCollection;

#[test]
fn reviews_are_seeded_and_default_empty() {
	let fake = FakeCollection::new();
	let review = Review {
		ease: 3,
		time_ms: 5,
		interval: 3,
	};
	fake.seed_reviews(1, vec![review]);
	let result = fake.reviews_of_cards(&[1, 2]).unwrap();
	assert_eq!(result[&1], [review]);
	assert_eq!(result[&2], Vec::new());
}
