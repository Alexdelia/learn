use crate::error::Error;

#[test]
fn rank_error_becomes_load_error_with_its_message() {
	assert_eq!(
		Error::from(rank::Error::Parse("no row".to_owned())),
		Error::Load("rank.tsv: no row".to_owned())
	);
}
