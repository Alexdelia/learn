use crate::claim::{Claim, ClaimScope};
use crate::claim_text::line_list;

fn claim(claimant: &str, scope: ClaimScope, state: &str, since: &str) -> Claim {
	Claim {
		claimant: claimant.to_owned(),
		scope,
		since: since.to_owned(),
		state: state.to_owned(),
	}
}

#[test]
fn line_list_names_every_claimant() {
	assert_eq!(
		line_list(&[
			claim("Morocco", ClaimScope::Whole, "under UN process", "1975"),
			claim("Polisario", ClaimScope::Part, "disputed", "1976"),
		]),
		"Morocco: whole, under UN process, since 1975\nPolisario: part, disputed, since 1976"
	);
}

#[test]
fn no_claim_gives_empty_text() {
	assert_eq!(line_list(&[]), "");
}
