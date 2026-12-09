use crate::claim::{Claim, ClaimScope};
use crate::claim_state::ClaimState;

#[test]
fn claim_parses_whole_and_part() {
	let whole: Claim = toml::from_str(
		"claimant = \"Polisario\"\nscope = \"whole\"\nstate = \"under UN process\"\nsince = \"1976\"",
	)
	.unwrap();
	let part: Claim = toml::from_str(
		"claimant = \"Morocco\"\nscope = \"part\"\nstate = \"disputed\"\nsince = \"1975\"",
	)
	.unwrap();

	assert_eq!(whole.scope, ClaimScope::Whole);
	assert_eq!(whole.claimant, "Polisario");
	assert_eq!(whole.state, ClaimState::UnderUnProcess);
	assert_eq!(whole.since, "1976");
	assert_eq!(part.scope, ClaimScope::Part);
}

#[test]
fn claim_rejects_unknown_scope() {
	let error = toml::from_str::<Claim>(
		"claimant = \"A\"\nscope = \"all\"\nstate = \"disputed\"\nsince = \"1\"",
	)
	.unwrap_err();

	assert!(error.to_string().contains("all"));
}

#[test]
fn claim_scope_displays_lowercase() {
	assert_eq!(ClaimScope::Whole.to_string(), "whole");
	assert_eq!(ClaimScope::Part.to_string(), "part");
}

#[test]
fn claim_rejects_unknown_state() {
	let error = toml::from_str::<Claim>(
		"claimant = \"A\"\nscope = \"part\"\nstate = \"mostly fine\"\nsince = \"1\"",
	)
	.unwrap_err();

	assert!(error.to_string().contains("mostly fine"));
}
