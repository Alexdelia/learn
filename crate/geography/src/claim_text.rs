use crate::claim::Claim;

#[must_use]
pub(crate) fn line_list(claim_list: &[Claim]) -> String {
	claim_list
		.iter()
		.map(|claim| {
			format!(
				"{}: {}, {}, since {}",
				claim.claimant, claim.scope, claim.state, claim.since
			)
		})
		.collect::<Vec<String>>()
		.join("\n")
}
