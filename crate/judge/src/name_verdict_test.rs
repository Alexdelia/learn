use crate::name_verdict::judge_name;
use crate::verdict::{Color, Verdict};

#[test]
fn official_without_accent_is_green() {
	assert_eq!(
		judge_name("turkiye", "T\u{fc}rkiye", &["Turkey"]),
		Verdict::new(Color::Green, "")
	);
}

#[test]
fn official_with_noise_is_green() {
	assert_eq!(
		judge_name("  COTE D'IVOIRE ,", "C\u{f4}te d'Ivoire", &[]),
		Verdict::new(Color::Green, "")
	);
}

#[test]
fn variant_is_orange_with_official() {
	assert_eq!(
		judge_name("Turkey", "T\u{fc}rkiye", &["Turkey"]),
		Verdict::new(Color::Orange, "variant, official is T\u{fc}rkiye")
	);
}

#[test]
fn second_variant_is_found() {
	assert_eq!(
		judge_name("burma", "Myanmar", &["Birmania", "Burma"]),
		Verdict::new(Color::Orange, "variant, official is Myanmar")
	);
}

#[test]
fn close_is_orange_with_official() {
	assert_eq!(
		judge_name("Bloemfontain", "Bloemfontein", &[]),
		Verdict::new(Color::Orange, "close: Bloemfontein")
	);
}

#[test]
fn far_is_red() {
	assert_eq!(judge_name("Paris", "Bloemfontein", &[]).color, Color::Red);
	assert_eq!(judge_name("Paris", "Bloemfontein", &[]).message, "");
}

#[test]
fn empty_is_no_answer() {
	assert_eq!(
		judge_name("", "France", &[]),
		Verdict::new(Color::Red, "no answer")
	);
	assert_eq!(
		judge_name("  , ", "France", &[]),
		Verdict::new(Color::Red, "no answer")
	);
}
