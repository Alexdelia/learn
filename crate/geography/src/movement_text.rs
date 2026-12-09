use core::iter;

use crate::conflict::Conflict;
use crate::government::Government;
use crate::host_share::HostShare;
use crate::referendum::Referendum;

#[must_use]
pub(crate) fn host_share_line(host_share: &HostShare) -> String {
	format!(
		"{}: {} of population, {} of area ({})",
		host_share.host, host_share.population, host_share.area, host_share.year
	)
}

#[must_use]
pub(crate) fn referendum_line(referendum: &Referendum) -> String {
	let recognition = if referendum.recognized {
		"recognized by host"
	} else {
		"not recognized by host"
	};
	format!(
		"{}: {} yes, turnout {}, {recognition}",
		referendum.date, referendum.yes, referendum.turnout
	)
}

#[must_use]
pub(crate) fn conflict_line(conflict: &Conflict) -> String {
	let period = conflict.end.as_ref().map_or_else(
		|| format!("since {}, ongoing", conflict.start),
		|end| format!("{} to {end}", conflict.start),
	);
	format!(
		"{period}: {}, {}",
		conflict.side_list.join(" vs "),
		conflict.outcome
	)
}

#[must_use]
pub(crate) fn government_line_list(government: &Government) -> Vec<String> {
	let head = format!("{} since {}", government.name, government.since);
	let control = (!government.control_list.is_empty())
		.then(|| format!("controls {}", government.control_list.join(", ")));
	iter::once(head).chain(control).collect()
}
