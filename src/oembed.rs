use crate::Result;
use serde::{Deserialize, Serialize};

/// An oEmbed 1.0 photo response for an image.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Oembed {
    /// Always `photo`.
    #[serde(rename = "type")]
    pub kind: String,
    /// Always `1.0`.
    pub version: String,
    /// The image's ID and tags, as in the title of the image page.
    pub title: String,
    /// The comma-separated names of the image's artists.
    pub author_name: Option<String>,
    /// The source URL of the image.
    pub author_url: Option<String>,
    /// The site's name.
    pub provider_name: String,
    /// The site's URL.
    pub provider_url: String,
    /// How long the response may be cached for, in seconds. Always 7200.
    pub cache_age: Option<i64>,
    pub thumbnail_url: Option<String>,
    pub thumbnail_width: Option<i64>,
    pub thumbnail_height: Option<i64>,
    /// The URL of the full-size image file.
    pub url: String,
    pub width: i64,
    pub height: i64,
    /// The image's ID.
    pub derpibooru_id: Option<i64>,
    /// The image's number of upvotes minus its number of downvotes.
    pub derpibooru_score: Option<i64>,
    /// The number of comments made on the image.
    pub derpibooru_comments: Option<i64>,
    /// The names of the image's tags.
    #[serde(default)]
    pub derpibooru_tags: Vec<String>,
}

impl crate::Client {
    /// Get the oEmbed response for an image page URL or a CDN image URL.
    pub async fn oembed<T: AsRef<str>>(&self, url: T) -> Result<Oembed> {
        self.get(&["oembed"], &[("url", url.as_ref())]).await
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::mock;
    use httptest::matchers::*;

    #[tokio::test]
    async fn oembed() {
        let (_server, cli) = mock(
            all_of![
                request::method_path("GET", "/api/v1/json/oembed"),
                request::query(url_decoded(contains((
                    "url",
                    "https://furbooru.org/images/2366"
                )))),
            ],
            include_bytes!("../testdata/oembed_2366.json"),
        );
        let oembed = cli
            .oembed("https://furbooru.org/images/2366")
            .await
            .unwrap();
        assert_eq!(oembed.kind, "photo");
        assert_eq!(oembed.derpibooru_id, Some(2366));
    }
}
