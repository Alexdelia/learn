use crate::host_share::{HostShare, number_field_list};
use crate::share::Share;

fn host_share(host: &str, population: u16, area: u16) -> HostShare {
	HostShare {
		area: Share::from_tenth(area),
		host: host.to_owned(),
		population: Share::from_tenth(population),
		source: "https://s".to_owned(),
		year: 2024,
	}
}

#[test]
fn parses_host_population_area_year_source() {
	let parsed: HostShare = toml::from_str(
		"host = \"Spain\"\npopulation = 16.4\narea = 6.3\nyear = 2024\nsource = \"https://s\"",
	)
	.unwrap();

	assert_eq!(parsed, host_share("Spain", 164, 63));
}

#[test]
fn source_defaults_to_empty() {
	let parsed: HostShare =
		toml::from_str("host = \"Spain\"\npopulation = 16.4\narea = 6.3\nyear = 2024").unwrap();

	assert_eq!(parsed.source, "");
}

#[test]
fn single_host_fills_number_field() {
	assert_eq!(
		number_field_list(&[host_share("Spain", 164, 65)]),
		[
			("host_population", "16".to_owned()),
			("host_area", "7".to_owned()),
		]
	);
}

#[test]
fn two_hosts_leave_number_empty() {
	assert_eq!(
		number_field_list(&[host_share("Turkey", 200, 300), host_share("Iraq", 100, 200)]),
		[
			("host_population", String::new()),
			("host_area", String::new())
		]
	);
}

#[test]
fn no_host_share_leaves_number_empty() {
	assert_eq!(
		number_field_list(&[]),
		[
			("host_population", String::new()),
			("host_area", String::new())
		]
	);
}

#[test]
fn share_rounding_to_zero_leaves_field_empty() {
	assert_eq!(
		number_field_list(&[host_share("China", 3, 128)]),
		[
			("host_population", String::new()),
			("host_area", "13".to_owned()),
		]
	);
}
