use crate::world_rank::WorldRank;

#[test]
fn parses_population_and_area_rank() {
	let rank: WorldRank = toml::from_str("population = 23\narea = 49").unwrap();

	assert_eq!(
		rank,
		WorldRank {
			area: Some(49),
			population: Some(23),
		}
	);
}

#[test]
fn every_rank_is_optional() {
	let rank: WorldRank = toml::from_str("").unwrap();

	assert_eq!(rank, WorldRank::default());
	assert_eq!(rank.population, None);
}

#[test]
fn unknown_rank_is_a_parse_error() {
	let error = toml::from_str::<WorldRank>("fame = 3").unwrap_err();

	assert!(error.to_string().contains("fame"));
}
