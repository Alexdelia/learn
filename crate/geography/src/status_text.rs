use crate::claim::Claim;
use crate::distinct::distinct;

#[must_use]
pub(crate) fn typed(controller: Option<&str>, claim_list: &[Claim]) -> String {
	distinct(
		controller
			.into_iter()
			.chain(claim_list.iter().map(|claim| claim.claimant.as_str())),
	)
	.join(", ")
}
