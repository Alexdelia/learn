use crate::frame::frame;
use core::ops::Add as _;

fn square(corner_x: f64, corner_y: f64, side: f64) -> Vec<(f64, f64)> {
	vec![
		(corner_x, corner_y),
		(corner_x.add(side), corner_y),
		(corner_x.add(side), corner_y.add(side)),
		(corner_x, corner_y.add(side)),
		(corner_x, corner_y),
	]
}

fn main_land() -> Vec<(f64, f64)> {
	square(0.0_f64, 0.0_f64, 10.0_f64)
}

#[test]
fn far_small_part_dropped() {
	let far_speck = square(50.0_f64, 50.0_f64, 1.0_f64);

	assert_eq!(frame(&[main_land(), far_speck]), [main_land()]);
}

#[test]
fn small_island_within_full_growth_kept() {
	let small_island = square(15.0_f64, 15.0_f64, 1.5_f64);

	assert_eq!(
		frame(&[main_land(), small_island.clone()]),
		[main_land(), small_island]
	);
}

#[test]
fn tiny_far_island_dropped() {
	let tiny_island = square(15.0_f64, 15.0_f64, 0.5_f64);

	assert_eq!(frame(&[main_land(), tiny_island]), [main_land()]);
}

#[test]
fn tiny_near_island_kept() {
	let tiny_island = square(11.0_f64, 11.0_f64, 0.1_f64);

	assert_eq!(
		frame(&[main_land(), tiny_island.clone()]),
		[main_land(), tiny_island]
	);
}

#[test]
fn large_far_part_kept() {
	let far_land = square(50.0_f64, 50.0_f64, 4.0_f64);

	assert_eq!(
		frame(&[far_land.clone(), main_land()]),
		[far_land, main_land()]
	);
}

#[test]
fn archipelago_kept() {
	let atoll_list = [0.0_f64, 10.0_f64, 20.0_f64, 30.0_f64, 40.0_f64]
		.map(|corner_x| square(corner_x, 0.0_f64, 1.0_f64))
		.to_vec();

	assert_eq!(frame(&atoll_list), atoll_list);
}

#[test]
fn empty_shape_stays_empty() {
	assert_eq!(frame(&[]), Vec::<Vec<(f64, f64)>>::new());
}
