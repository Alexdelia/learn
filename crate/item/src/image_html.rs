#[must_use]
pub fn image_html(media_name: &str) -> String {
	format!("<img src=\"{media_name}\">")
}
