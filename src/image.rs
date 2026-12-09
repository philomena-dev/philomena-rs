use crate::{Pagination, Result};
use reqwest::multipart::{Form, Part};
use serde::{Deserialize, Serialize, Serializer};
use std::fmt;

/// An image.
///
/// Images that have been deleted (`hidden_from_users` is `true`) only have
/// `id`, `created_at`, `updated_at`, `first_seen_at`, `duplicate_of`,
/// `deletion_reason` and `hidden_from_users` set.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Image {
    /// The image's ID.
    pub id: i64,
    /// The creation time, in UTC, of the image.
    pub created_at: String,
    /// The time, in UTC, the image was last updated.
    pub updated_at: String,
    /// The time, in UTC, the image was first seen (before any duplicate merging).
    pub first_seen_at: String,
    /// The image's width, in pixels.
    pub width: Option<i64>,
    /// The image's height, in pixels.
    pub height: Option<i64>,
    /// The MIME type of this image.
    pub mime_type: Option<MimeType>,
    /// The number of bytes the image's file contains.
    pub size: Option<i64>,
    /// The number of bytes the originally uploaded file contained.
    pub orig_size: Option<i64>,
    /// The number of seconds the image lasts, if animated.
    pub duration: Option<f64>,
    /// Whether the image is animated.
    pub animated: Option<bool>,
    /// The file extension of the image.
    pub format: Option<ImageFormat>,
    /// The image's width divided by its height.
    pub aspect_ratio: Option<f64>,
    /// The filename that the image was uploaded with.
    pub name: Option<String>,
    /// The SHA512 hash of this image after it has been processed.
    pub sha512_hash: Option<String>,
    /// The SHA512 hash of the image as it was originally uploaded.
    pub orig_sha512_hash: Option<String>,
    /// The names of the image's tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// The IDs of the image's tags.
    #[serde(default)]
    pub tag_ids: Vec<i64>,
    /// The image's uploader. `None` if uploaded anonymously.
    pub uploader: Option<String>,
    /// The ID of the image's uploader. `None` if uploaded anonymously.
    pub uploader_id: Option<i64>,
    /// The lower bound of the Wilson score interval for the image, based on its
    /// upvotes and downvotes, given a z-score corresponding to a confidence of
    /// 99.5%.
    pub wilson_score: Option<f64>,
    /// Internal image intensity data for deduplication purposes. `None` if the
    /// intensities have not been generated yet.
    pub intensities: Option<Intensities>,
    /// The image's number of upvotes minus its number of downvotes.
    pub score: Option<i64>,
    /// The image's number of upvotes.
    pub upvotes: Option<i64>,
    /// The image's number of downvotes.
    pub downvotes: Option<i64>,
    /// The image's number of faves.
    pub faves: Option<i64>,
    /// The number of users who have hidden the image.
    pub hides: Option<i64>,
    /// The number of comments made on the image.
    pub comment_count: Option<i64>,
    /// The number of tags on the image.
    pub tag_count: Option<i64>,
    /// The image's description.
    pub description: Option<String>,
    /// Deprecated: use `source_urls` instead. The first source URL of the image,
    /// intended for legacy applications only.
    pub source_url: Option<String>,
    /// All source URLs provided for the image. May be empty.
    #[serde(default)]
    pub source_urls: Vec<String>,
    /// The image's view URL, including tags.
    pub view_url: Option<String>,
    /// URLs of the image's resized versions.
    pub representations: Option<Representations>,
    /// Whether the image has finished thumbnail generation. Do not load images
    /// from `view_url` or `representations` if this is false.
    pub thumbnails_generated: Option<bool>,
    /// Whether the image has finished optimization.
    pub processed: Option<bool>,
    /// The reason the image was deleted for a rule violation, if any.
    pub deletion_reason: Option<String>,
    /// The ID of the image this image was merged into, if any.
    pub duplicate_of: Option<i64>,
    /// Whether the image is hidden, which happens when it is merged or deleted
    /// for a rule violation.
    pub hidden_from_users: bool,
    /// Whether the image is hit by the current filter. Only present on
    /// single-image responses.
    pub spoilered: Option<bool>,
}

/// The MIME type of an image file.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum MimeType {
    #[serde(rename = "image/gif")]
    Gif,
    #[serde(rename = "image/jpeg")]
    Jpeg,
    #[serde(rename = "image/png")]
    Png,
    #[serde(rename = "image/svg+xml")]
    Svg,
    #[serde(rename = "video/webm")]
    Webm,
    /// A MIME type that is not in the API specification.
    #[serde(untagged)]
    Other(String),
}

/// The file extension of an image.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum ImageFormat {
    Gif,
    Jpg,
    Jpeg,
    Png,
    Svg,
    Webm,
    /// A format that is not in the API specification.
    #[serde(untagged)]
    Other(String),
}

/// Average color intensities of the image's four corner quadrants, used for
/// reverse image search.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Intensities {
    pub ne: f64,
    pub nw: f64,
    pub se: f64,
    pub sw: f64,
}

/// URLs of an image's resized versions. A size is only downscaled if the image
/// is larger than it; otherwise the URL points at the full image.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Representations {
    pub full: Option<String>,
    /// At most 1024x4096.
    pub tall: String,
    /// At most 1280x1024.
    pub large: String,
    /// At most 800x600.
    pub medium: String,
    /// At most 320x240.
    pub small: String,
    /// At most 250x250.
    pub thumb: String,
    /// At most 150x150.
    pub thumb_small: String,
    /// At most 50x50.
    pub thumb_tiny: String,
    /// WebM video version. GIF images only.
    pub webm: Option<String>,
    /// MP4 video version. GIF images only.
    pub mp4: Option<String>,
}

/// An interaction (vote, fave or hide) the authenticated user has with an image.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Interaction {
    pub image_id: i64,
    pub user_id: i64,
    pub interaction_type: InteractionType,
    pub value: InteractionValue,
}

/// The kind of an [`Interaction`].
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum InteractionType {
    #[default]
    Voted,
    Faved,
    Hidden,
    /// An interaction type that is not in the API specification.
    #[serde(untagged)]
    Other(String),
}

/// The value of an [`Interaction`]: the direction of a vote, or empty for faves
/// and hides.
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum InteractionValue {
    Up,
    Down,
    #[default]
    #[serde(rename = "")]
    Empty,
    /// A value that is not in the API specification.
    #[serde(untagged)]
    Other(String),
}

/// A single image, along with the authenticated user's interactions with it.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImageResponse {
    pub image: Image,
    /// Empty for anonymous requests.
    pub interactions: Vec<Interaction>,
}

/// A page of images, along with the authenticated user's interactions with them.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImageSearchResponse {
    pub images: Vec<Image>,
    /// Empty for anonymous requests.
    pub interactions: Vec<Interaction>,
    /// The total number of images matching the query.
    pub total: i64,
}

/// Parameters for [`Client::image_search`](crate::Client::image_search).
#[derive(Default, Debug, Clone, PartialEq, Serialize)]
pub struct ImageSearch {
    /// The search query, in the site's search syntax (e.g.
    /// `safe, first_seen_at.gt:3 days ago`).
    pub q: String,
    /// Use this filter instead of the user's current filter (or the default
    /// filter, for anonymous requests).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_id: Option<u64>,
    #[serde(flatten)]
    pub pagination: Pagination,
    #[serde(rename = "sf", skip_serializing_if = "Option::is_none")]
    pub sort_field: Option<SortField>,
    #[serde(rename = "sd", skip_serializing_if = "Option::is_none")]
    pub sort_direction: Option<SortDirection>,
    /// Moderators only: which deleted images to include.
    #[serde(rename = "del", skip_serializing_if = "Option::is_none")]
    pub deleted: Option<DeletedImages>,
    /// Authenticated users only: include images the user has hidden.
    #[serde(skip_serializing_if = "is_false", serialize_with = "serialize_flag")]
    pub hidden: bool,
}

impl ImageSearch {
    /// Search for images matching `q`, in the site's search syntax.
    pub fn new<T: Into<String>>(q: T) -> Self {
        Self {
            q: q.into(),
            ..Self::default()
        }
    }

    pub fn filter_id(mut self, filter_id: u64) -> Self {
        self.filter_id = Some(filter_id);
        self
    }

    pub fn page(mut self, page: u32) -> Self {
        self.pagination.page = Some(page);
        self
    }

    pub fn per_page(mut self, per_page: u32) -> Self {
        self.pagination.per_page = Some(per_page);
        self
    }

    pub fn sort(mut self, field: SortField, direction: SortDirection) -> Self {
        self.sort_field = Some(field);
        self.sort_direction = Some(direction);
        self
    }

    pub fn deleted(mut self, deleted: DeletedImages) -> Self {
        self.deleted = Some(deleted);
        self
    }

    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }
}

fn is_false(b: &bool) -> bool {
    !b
}

fn serialize_flag<S: Serializer>(_: &bool, s: S) -> std::result::Result<S::Ok, S::Error> {
    s.serialize_str("1")
}

/// The field to sort image search results by.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SortField {
    Id,
    UpdatedAt,
    FirstSeenAt,
    AspectRatio,
    Faves,
    Downvotes,
    Upvotes,
    Width,
    Height,
    Score,
    CommentCount,
    TagCount,
    WilsonScore,
    Pixels,
    Size,
    Duration,
    Hides,
    /// `_score`: relevance to the query.
    Relevance,
    /// `random`: a different random order on every request.
    Random,
    /// `random:<seed>`: a random order that is the same for every request with
    /// the same seed.
    RandomSeed(u64),
    /// `gallery_id:<id>`: the order of the images in a gallery.
    GalleryId(u64),
}

impl fmt::Display for SortField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            SortField::Id => "id",
            SortField::UpdatedAt => "updated_at",
            SortField::FirstSeenAt => "first_seen_at",
            SortField::AspectRatio => "aspect_ratio",
            SortField::Faves => "faves",
            SortField::Downvotes => "downvotes",
            SortField::Upvotes => "upvotes",
            SortField::Width => "width",
            SortField::Height => "height",
            SortField::Score => "score",
            SortField::CommentCount => "comment_count",
            SortField::TagCount => "tag_count",
            SortField::WilsonScore => "wilson_score",
            SortField::Pixels => "pixels",
            SortField::Size => "size",
            SortField::Duration => "duration",
            SortField::Hides => "hides",
            SortField::Relevance => "_score",
            SortField::Random => "random",
            SortField::RandomSeed(seed) => return write!(f, "random:{seed}"),
            SortField::GalleryId(id) => return write!(f, "gallery_id:{id}"),
        };
        f.write_str(name)
    }
}

impl Serialize for SortField {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

/// The direction to sort image search results in. The server defaults to
/// descending.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Which deleted images an image search includes. Moderators only; by default,
/// deleted images are left out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum DeletedImages {
    /// `1`: deleted images as well as the rest.
    #[serde(rename = "1")]
    Include,
    /// `deleted`: only images deleted for a rule violation, leaving out images
    /// merged into another image.
    #[serde(rename = "deleted")]
    Deleted,
    /// `only`: only deleted images, including images merged into another image.
    #[serde(rename = "only")]
    Only,
}

/// An image to upload or to search for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageInput {
    /// A direct link to the image, which the server fetches.
    Url(String),
    /// The image file itself, sent as a multipart upload. Uploading files is
    /// usually only enabled on self-hosted instances.
    File { file_name: String, bytes: Vec<u8> },
}

impl From<String> for ImageInput {
    fn from(url: String) -> Self {
        ImageInput::Url(url)
    }
}

impl From<&str> for ImageInput {
    fn from(url: &str) -> Self {
        ImageInput::Url(url.to_owned())
    }
}

/// Metadata for an image upload.
#[derive(Default, Debug, Clone, PartialEq, Serialize)]
pub struct ImageMeta {
    /// Comma-separated list of tags. At least three tags are required (five on
    /// Furbooru), including a rating tag.
    pub tag_input: String,
    /// The image's description, in Markdown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The source URL of the image. Must start with `http://` or `https://`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    /// The source URLs of the image, for images with more than one source.
    #[serde(
        skip_serializing_if = "Vec::is_empty",
        serialize_with = "serialize_sources"
    )]
    pub sources: Vec<String>,
    /// Whether to post the image anonymously.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anonymous: Option<bool>,
}

/// Serialize sources the way Philomena expects them in form parameters:
/// `{"0": {"source": "..."}, "1": {"source": "..."}}`.
fn serialize_sources<S: Serializer>(
    sources: &[String],
    s: S,
) -> std::result::Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Source<'a> {
        source: &'a str,
    }

    s.collect_map(
        sources
            .iter()
            .enumerate()
            .map(|(i, source)| (i.to_string(), Source { source })),
    )
}

impl ImageMeta {
    /// Add the metadata to a multipart upload form as `image[...]` fields.
    fn add_to_form(self, mut form: Form) -> Form {
        form = form.text("image[tag_input]", self.tag_input);
        if let Some(description) = self.description {
            form = form.text("image[description]", description);
        }
        if let Some(source_url) = self.source_url {
            form = form.text("image[source_url]", source_url);
        }
        for (i, source) in self.sources.into_iter().enumerate() {
            form = form.text(format!("image[sources][{i}][source]"), source);
        }
        if let Some(anonymous) = self.anonymous {
            form = form.text("image[anonymous]", anonymous.to_string());
        }
        form
    }
}

/// Parameters for [`Client::reverse_image_search`](crate::Client::reverse_image_search).
#[derive(Default, Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ReverseSearch {
    /// The maximum allowed corner intensity difference. Smaller values return
    /// closer matches. The server defaults to 0.25.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance: Option<f64>,
    /// The maximum number of results to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

impl ReverseSearch {
    pub fn distance(mut self, distance: f64) -> Self {
        self.distance = Some(distance);
        self
    }

    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }
}

#[derive(Serialize)]
struct FilterId {
    #[serde(skip_serializing_if = "Option::is_none")]
    filter_id: Option<u64>,
}

impl crate::Client {
    /// Get the most recently featured image.
    ///
    /// `filter_id` overrides the current filter for this request, which decides
    /// whether the image is spoilered.
    pub async fn featured_image(&self, filter_id: Option<u64>) -> Result<ImageResponse> {
        self.get(&["images", "featured"], &FilterId { filter_id })
            .await
    }

    /// Get an image by ID.
    ///
    /// `filter_id` overrides the current filter for this request, which decides
    /// whether the image is spoilered.
    pub async fn image(&self, id: u64, filter_id: Option<u64>) -> Result<ImageResponse> {
        self.get(&["images", &id.to_string()], &FilterId { filter_id })
            .await
    }

    /// Search for images. Results honor the current filter.
    pub async fn image_search(&self, search: &ImageSearch) -> Result<ImageSearchResponse> {
        self.get(&["search", "images"], search).await
    }

    /// Find images that look like `image`. Returns no images if the image could
    /// not be analyzed.
    pub async fn reverse_image_search(
        &self,
        image: impl Into<ImageInput>,
        options: ReverseSearch,
    ) -> Result<ImageSearchResponse> {
        let req = self
            .json_api(reqwest::Method::POST, &["search", "reverse"])?
            .query(&options);

        let req = match image.into() {
            ImageInput::Url(url) => req.query(&[("url", url)]),
            ImageInput::File { file_name, bytes } => req.multipart(
                Form::new().part("image[image]", Part::bytes(bytes).file_name(file_name)),
            ),
        };

        crate::fetch(req).await
    }

    /// Upload an image to the booru. Requires an API key.
    ///
    /// Test this call with a custom instance of philomena. Abuse of this call will
    /// likely result in a ban from the booru you are posting things to.
    pub async fn post_image(&self, image: impl Into<ImageInput>, meta: ImageMeta) -> Result<Image> {
        let req = self.json_api(reqwest::Method::POST, &["images"])?;

        let req = match image.into() {
            ImageInput::Url(url) => {
                self.cli.get(&url).send().await?.error_for_status()?;

                #[derive(Serialize)]
                struct CreateImage {
                    url: String,
                    image: ImageMeta,
                }

                req.json(&CreateImage { url, image: meta })
            }
            ImageInput::File { file_name, bytes } => {
                let form =
                    Form::new().part("image[image]", Part::bytes(bytes).file_name(file_name));
                req.multipart(meta.add_to_form(form))
            }
        };

        let resp: ImageResponse = crate::fetch(req).await?;
        Ok(resp.image)
    }

    /// Get the RSS 2.0 feed of the authenticated user's watched images. Requires
    /// an API key.
    pub async fn watched_rss(&self, page: Pagination) -> Result<String> {
        let req = self
            .request(reqwest::Method::GET, &["api", "v1", "rss", "watched"])?
            .query(&page);
        Ok(crate::send(req).await?.text().await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::mock;
    use httptest::{matchers::*, responders::*};

    #[tokio::test]
    async fn featured_image() {
        let (_server, cli) = mock(
            all_of![
                request::method_path("GET", "/api/v1/json/images/featured"),
                request::query(url_decoded(contains(("filter_id", "56027")))),
            ],
            include_bytes!("../testdata/featured.json"),
        );
        cli.featured_image(Some(56027)).await.unwrap();
    }

    #[tokio::test]
    async fn image() {
        let (_server, cli) = mock(
            request::method_path("GET", "/api/v1/json/images/2336"),
            include_bytes!("../testdata/image_2336.json"),
        );
        let resp = cli.image(2336, None).await.unwrap();
        assert_eq!(resp.image.id, 2366);
        assert_eq!(resp.image.mime_type, Some(MimeType::Jpeg));
        assert_eq!(resp.image.format, Some(ImageFormat::Jpg));
    }

    #[tokio::test]
    async fn image_search() {
        let (_server, cli) = mock(
            all_of![
                request::method_path("GET", "/api/v1/json/search/images"),
                request::query(url_decoded(all_of![
                    contains(("q", "orca")),
                    contains(("page", "2")),
                    contains(("per_page", "50")),
                    contains(("sf", "random:42")),
                    contains(("sd", "asc")),
                    contains(("del", "1")),
                    contains(("hidden", "1")),
                ])),
            ],
            include_bytes!("../testdata/search_images.json"),
        );
        let search = ImageSearch::new("orca")
            .page(2)
            .per_page(50)
            .sort(SortField::RandomSeed(42), SortDirection::Asc)
            .deleted(DeletedImages::Include)
            .hidden(true);
        let resp = cli.image_search(&search).await.unwrap();
        assert!(!resp.images.is_empty());
    }

    #[tokio::test]
    async fn reverse_image_search() {
        let (_server, cli) = mock(
            all_of![
                request::method_path("POST", "/api/v1/json/search/reverse"),
                request::query(url_decoded(all_of![
                    contains(("url", "https://example.com/orca.png")),
                    contains(("distance", "0.5")),
                    not(contains(key("limit"))),
                ])),
            ],
            include_bytes!("../testdata/search_images.json"),
        );
        cli.reverse_image_search(
            "https://example.com/orca.png",
            ReverseSearch::default().distance(0.5),
        )
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn post_image_file() {
        let (_server, cli) = mock(
            all_of![
                request::method_path("POST", "/api/v1/json/images"),
                request::headers(contains(("content-type", matches("^multipart/form-data")))),
                request::body(matches(r#"name="image\[sources\]\[1\]\[source\]""#)),
            ],
            include_bytes!("../testdata/image_2336.json"),
        );
        let meta = ImageMeta {
            tag_input: "safe, orca, dragon".into(),
            sources: vec![
                "https://example.com/a".into(),
                "https://example.com/b".into(),
            ],
            ..ImageMeta::default()
        };
        let input = ImageInput::File {
            file_name: "orca.png".into(),
            bytes: vec![0x89, b'P', b'N', b'G'],
        };
        cli.post_image(input, meta).await.unwrap();
    }

    #[test]
    fn image_meta_json() {
        let meta = ImageMeta {
            tag_input: "safe, orca, dragon".into(),
            sources: vec!["https://example.com/a".into()],
            ..ImageMeta::default()
        };
        assert_eq!(
            serde_json::to_value(&meta).unwrap(),
            serde_json::json!({
                "tag_input": "safe, orca, dragon",
                "sources": {"0": {"source": "https://example.com/a"}},
            })
        );
    }

    #[test]
    fn unknown_enum_values() {
        let mime: MimeType = serde_json::from_str(r#""video/mp4""#).unwrap();
        assert_eq!(mime, MimeType::Other("video/mp4".into()));
        let value: InteractionValue = serde_json::from_str(r#""""#).unwrap();
        assert_eq!(value, InteractionValue::Empty);
    }

    #[test]
    fn deleted_image() {
        let image: Image = serde_json::from_value(serde_json::json!({
            "id": 1,
            "created_at": "2020-01-01T00:00:00Z",
            "updated_at": "2020-01-01T00:00:00Z",
            "first_seen_at": "2020-01-01T00:00:00Z",
            "duplicate_of": 2,
            "deletion_reason": null,
            "hidden_from_users": true,
        }))
        .unwrap();
        assert_eq!(image.duplicate_of, Some(2));
        assert!(image.tags.is_empty());
    }

    #[tokio::test]
    async fn watched_rss() {
        let server = httptest::Server::run();
        server.expect(
            httptest::Expectation::matching(request::method_path("GET", "/api/v1/rss/watched"))
                .respond_with(status_code(200).body("<rss></rss>")),
        );
        let api_base: &str = &format!("{}", server.url("/"));
        let cli = crate::Client::new(api_base, "test", "42069").unwrap();
        assert_eq!(
            cli.watched_rss(Pagination::default()).await.unwrap(),
            "<rss></rss>"
        );
    }
}
