use test_support::FakeTransport;

use crate::commons::{fetch, info_url};
use crate::error::Error;

const ORIGINAL: &str = "https://upload.wikimedia.org/Bromine_vial.svg";
const THUMB: &str = "https://upload.wikimedia.org/thumb/Bromine_vial.jpg/500px-Bromine_vial.jpg";

fn info_body(thumb: &str, artist: &str) -> Vec<u8> {
	sized_body(thumb, artist, "image/jpeg", (500, 500, 500))
}

fn sized_body(
	thumb: &str,
	artist: &str,
	mime: &str,
	(width, height, thumbheight): (u64, u64, u64),
) -> Vec<u8> {
	format!(
		r#"{{"query":{{"pages":[{{"title":"File:Bromine_vial.jpg","imageinfo":[{{"url":"{ORIGINAL}","mime":"{mime}","width":{width},"height":{height},"thumbwidth":500,"thumbheight":{thumbheight},"thumburl":"{thumb}","descriptionurl":"https://commons.wikimedia.org/wiki/File:Bromine_vial.jpg","extmetadata":{{"Artist":{{"value":{artist}}},"LicenseShortName":{{"value":"CC BY-SA 4.0"}}}}}}]}}]}}}}"#
	)
	.into_bytes()
}

fn artist(html: &str) -> String {
	serde_json::to_string(html).unwrap()
}

fn fake(thumb: &str, html: &str) -> FakeTransport {
	let fake = FakeTransport::new();
	fake.respond(
		&info_url("Bromine_vial.jpg"),
		Ok(info_body(thumb, &artist(html))),
	);
	fake.respond(thumb, Ok(vec![1, 2, 3]));
	fake
}

#[test]
fn info_url_for_title() {
	assert_eq!(
		info_url("File:Bromine_vial.jpg"),
		"https://commons.wikimedia.org/w/api.php?action=query&format=json&formatversion=2&prop=imageinfo&iiprop=url%7Csize%7Cmime%7Cextmetadata&iiurlwidth=500&titles=File%3ABromine_vial.jpg"
	);
}

#[test]
fn prefix_not_doubled() {
	assert_eq!(
		info_url("Bromine_vial.jpg"),
		info_url("File:Bromine_vial.jpg")
	);
}

#[test]
fn spaces_become_underscores() {
	assert!(info_url("A b.jpg").ends_with("titles=File%3AA_b.jpg"));
}

#[test]
fn fetches_thumbnail_and_attribution() {
	let fake = fake(THUMB, r#"<a href=\"x\">Jane Doe</a>"#);

	let fetched = fetch(&fake, "File:Bromine_vial.jpg").unwrap();

	assert_eq!(fetched.bytes, vec![1, 2, 3]);
	assert_eq!(fetched.extension, "jpg");
	assert_eq!(fetched.author, "Jane Doe");
	assert_eq!(fetched.license, "CC BY-SA 4.0");
	assert_eq!(
		fetched.source,
		"https://commons.wikimedia.org/wiki/File:Bromine_vial.jpg"
	);
	assert_eq!(fake.request_list().len(), 2);
}

#[test]
fn svg_thumbnail_is_png() {
	let fake = fake_for(
		"X.svg",
		"https://upload.wikimedia.org/thumb/X.svg/500px-X.svg.PNG",
	);

	assert_eq!(fetch(&fake, "X.svg").unwrap().extension, "png");
}

#[test]
fn thumbnail_query_is_ignored() {
	let fake = fake_for(
		"X.jpg",
		"https://upload.wikimedia.org/thumb/X.jpg/500px-X.jpg?utm_source=a.b&utm_content=thumbnail",
	);

	assert_eq!(fetch(&fake, "X.jpg").unwrap().extension, "jpg");
}

#[test]
fn thumbnail_fragment_is_ignored() {
	let fake = fake_for(
		"X.jpg",
		"https://upload.wikimedia.org/thumb/X.jpg/500px-X.jpg#frag.x",
	);

	assert_eq!(fetch(&fake, "X.jpg").unwrap().extension, "jpg");
}

#[test]
fn thumbnail_query_then_fragment_is_ignored() {
	let fake = fake_for(
		"X.jpg",
		"https://upload.wikimedia.org/thumb/X.jpg/500px-X.jpg?a=b#c.d",
	);

	assert_eq!(fetch(&fake, "X.jpg").unwrap().extension, "jpg");
}

#[test]
fn jpeg_extension_becomes_jpg() {
	for thumb in [
		"https://upload.wikimedia.org/thumb/X.jpeg/500px-X.jpeg",
		"https://upload.wikimedia.org/thumb/X.JPEG/500px-X.JPEG",
	] {
		let fake = fake_for("X.jpeg", thumb);

		assert_eq!(fetch(&fake, "X.jpeg").unwrap().extension, "jpg", "{thumb}");
	}
}

fn fake_for(title: &str, thumb: &str) -> FakeTransport {
	let fake = FakeTransport::new();
	fake.respond(&info_url(title), Ok(info_body(thumb, &artist("A"))));
	fake.respond(thumb, Ok(Vec::new()));
	fake
}

#[test]
fn missing_metadata_is_empty() {
	let fake = FakeTransport::new();
	fake.respond(
		&info_url("A.jpg"),
		Ok(format!(
			r#"{{"query":{{"pages":[{{"imageinfo":[{{"url":"u","mime":"image/jpeg","width":1,"height":1,"thumbwidth":1,"thumbheight":1,"thumburl":"{THUMB}","descriptionurl":"d"}}]}}]}}}}"#
		)
		.into_bytes()),
	);
	fake.respond(THUMB, Ok(Vec::new()));

	let fetched = fetch(&fake, "A.jpg").unwrap();

	assert_eq!(fetched.author, "");
	assert_eq!(fetched.license, "");
}

#[test]
fn missing_page_is_not_found() {
	let fake = FakeTransport::new();
	fake.respond(
		&info_url("Nope.jpg"),
		Ok(br#"{"query":{"pages":[{"title":"File:Nope.jpg","missing":true}]}}"#.to_vec()),
	);

	assert_eq!(
		fetch(&fake, "Nope.jpg"),
		Err(Error::NotFound("Nope.jpg".to_owned()))
	);
}

#[test]
fn no_page_at_all_is_not_found() {
	let fake = FakeTransport::new();
	fake.respond(
		&info_url("Nope.jpg"),
		Ok(br#"{"query":{"pages":[]}}"#.to_vec()),
	);

	assert_eq!(
		fetch(&fake, "Nope.jpg"),
		Err(Error::NotFound("Nope.jpg".to_owned()))
	);
}

#[test]
fn bad_json_is_decode_error() {
	let fake = FakeTransport::new();
	fake.respond(&info_url("A.jpg"), Ok(b"nope".to_vec()));

	assert!(matches!(fetch(&fake, "A.jpg"), Err(Error::Decode(_))));
}

#[test]
fn thumbnail_without_extension_is_decode_error() {
	let fake = fake("https://upload.wikimedia.org/thumb/noext", "A");

	assert!(matches!(
		fetch(&fake, "Bromine_vial.jpg"),
		Err(Error::Decode(_))
	));
}

#[test]
fn info_failure_is_fetch_error() {
	let fake = FakeTransport::new();

	assert!(matches!(fetch(&fake, "A.jpg"), Err(Error::Fetch(_))));
}

#[test]
fn thumbnail_failure_is_fetch_error() {
	let fake = FakeTransport::new();
	fake.respond(&info_url("A.jpg"), Ok(info_body(THUMB, &artist("A"))));

	assert!(matches!(fetch(&fake, "A.jpg"), Err(Error::Fetch(_))));
}

#[test]
fn info_url_encodes_special_title() {
	assert!(info_url("A&b?\u{e9}.jpg").ends_with("titles=File%3AA%26b%3F%C3%A9.jpg"));
}

#[test]
fn lowercase_prefix_not_doubled() {
	assert_eq!(info_url("file:A.jpg"), info_url("A.jpg"));
}

#[test]
fn missing_thumburl_is_decode_error() {
	let fake = FakeTransport::new();
	fake.respond(
		&info_url("A.jpg"),
		Ok(br#"{"query":{"pages":[{"imageinfo":[{"descriptionurl":"d"}]}]}}"#.to_vec()),
	);

	assert!(matches!(fetch(&fake, "A.jpg"), Err(Error::Decode(_))));
}

#[test]
fn empty_extension_is_decode_error() {
	let fake = fake("https://upload.wikimedia.org/thumb/x.", "A");

	assert!(matches!(
		fetch(&fake, "Bromine_vial.jpg"),
		Err(Error::Decode(_))
	));
}

#[test]
fn non_alphanumeric_extension_is_decode_error() {
	let fake = fake("https://upload.wikimedia.org/thumb/x.p%2Fng", "A");

	assert!(matches!(
		fetch(&fake, "Bromine_vial.jpg"),
		Err(Error::Decode(_))
	));
}

fn svg_fake(size: (u64, u64, u64)) -> FakeTransport {
	let fake = FakeTransport::new();
	fake.respond(
		&info_url("Bromine_vial.svg"),
		Ok(sized_body(THUMB, &artist("A"), "image/svg+xml", size)),
	);
	fake.respond(THUMB, Ok(vec![1, 2, 3]));
	fake.respond(ORIGINAL, Ok(b"<svg/>".to_vec()));
	fake
}

#[test]
fn svg_source_fetches_original() {
	let fake = svg_fake((500, 500, 500));

	let fetched = fetch(&fake, "Bromine_vial.svg").unwrap();

	assert_eq!(fetched.original, Some(b"<svg/>".to_vec()));
	assert_eq!(fetched.bytes, vec![1, 2, 3]);
	assert_eq!(fake.request_list().len(), 3);
	assert_eq!(fetched.drawn_height, Some(500));
}

#[test]
fn svg_source_drawn_height_is_floored() {
	let fake = svg_fake((1005, 567, 282));

	assert_eq!(
		fetch(&fake, "Bromine_vial.svg").unwrap().drawn_height,
		Some(282)
	);
}

#[test]
fn svg_original_failure_is_fetch_error() {
	let fake = FakeTransport::new();
	fake.respond(
		&info_url("Bromine_vial.svg"),
		Ok(sized_body(THUMB, &artist("A"), "image/svg+xml", (1, 1, 1))),
	);
	fake.respond(THUMB, Ok(vec![1]));

	assert!(matches!(
		fetch(&fake, "Bromine_vial.svg"),
		Err(Error::Fetch(_))
	));
}

#[test]
fn raster_source_has_no_original() {
	let fake = FakeTransport::new();
	fake.respond(
		&info_url("Bromine_vial.jpg"),
		Ok(sized_body(
			THUMB,
			&artist("A"),
			"image/jpeg",
			(1005, 567, 282),
		)),
	);
	fake.respond(THUMB, Ok(vec![1, 2, 3]));

	let fetched = fetch(&fake, "Bromine_vial.jpg").unwrap();

	assert_eq!(fetched.original, None);
	assert_eq!(fetched.drawn_height, None);
	assert_eq!(fake.request_list().len(), 2);
}

#[test]
fn missing_mime_is_decode_error() {
	let fake = FakeTransport::new();
	fake.respond(
		&info_url("A.jpg"),
		Ok(br#"{"query":{"pages":[{"imageinfo":[{"url":"u","width":1,"height":1,"thumbwidth":1,"thumbheight":1,"thumburl":"t.jpg","descriptionurl":"d"}]}]}}"#.to_vec()),
	);

	assert!(matches!(fetch(&fake, "A.jpg"), Err(Error::Decode(_))));
}
