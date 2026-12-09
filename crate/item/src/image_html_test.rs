use crate::image_html::image_html;

#[test]
fn image_html_points_at_the_media_name() {
	assert_eq!(
		image_html("learn-geography-fiji-outline.svg"),
		"<img src=\"learn-geography-fiji-outline.svg\">"
	);
}
