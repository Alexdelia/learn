use crate::claim::{Claim, ClaimScope};
use crate::claim_state::ClaimState;
use crate::status_text::typed;

fn claim(claimant: &str) -> Claim {
	Claim {
		claimant: claimant.to_owned(),
		scope: ClaimScope::Whole,
		since: "1975".to_owned(),
		state: ClaimState::Disputed,
	}
}

#[test]
fn controller_then_claimant() {
	assert_eq!(
		typed(Some("Morocco"), &[claim("Morocco"), claim("SADR")]),
		"Morocco, SADR"
	);
}

#[test]
fn controller_only() {
	assert_eq!(typed(Some("Denmark"), &[]), "Denmark");
}

#[test]
fn claim_only() {
	assert_eq!(
		typed(None, &[claim("SADR"), claim("Morocco")]),
		"SADR, Morocco"
	);
}

#[test]
fn plain_country_empty() {
	assert_eq!(typed(None, &[]), "");
}
