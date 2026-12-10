use test_support::FakeTransport;

pub(crate) fn flag_transport(title: &str) -> FakeTransport {
	image_transport(title, "jpg", vec![7])
}

pub(crate) fn broken_png_transport(title: &str) -> FakeTransport {
	image_transport(title, "png", vec![7])
}

fn image_transport(title: &str, extension: &str, bytes: Vec<u8>) -> FakeTransport {
	let thumb = format!("https://upload.wikimedia.org/thumb/{title}/500px-{title}.{extension}");
	let transport = FakeTransport::new();
	transport.respond(
		&picture::info_url(title),
		Ok(format!(
			r#"{{"query":{{"pages":[{{"imageinfo":[{{"url":"u","mime":"image/png","width":500,"height":500,"thumbwidth":500,"thumburl":"{thumb}","descriptionurl":"https://commons.wikimedia.org/wiki/File:{title}","extmetadata":{{"Artist":{{"value":"Jane"}},"LicenseShortName":{{"value":"CC0"}}}}}}]}}]}}}}"#
		)
		.into_bytes()),
	);
	transport.respond(&thumb, Ok(bytes));
	transport
}
