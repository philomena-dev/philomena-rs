/*!
A client for [Philomena](https://github.com/philomena-dev/philomena) (the software that powers boorus such as [Furbooru](https://furbooru.org) and [Derpibooru](https://derpibooru.org))
written in Rust. The APIs for Philomena instances is near identical, so this crate
can work with most of them; however it is optimized for mainline Philomena. Any time new Philomena versions
change the API, this crate will follow these changes.

The types and endpoints follow Philomena's
[OpenAPI specification](https://github.com/philomena-dev/philomena/blob/master/openapi.yaml).

Usage is simple:

```
// don't put this in your code
unsafe {
    std::env::set_var("API_USERNAME", "Alicia");
    std::env::set_var("API_TOKEN", "42069");
}

let user_agent = format!(
    "philomena-rs bot/0.5.0 (by {})",
    std::env::var("API_USERNAME").expect("API_USERNAME must be set")
);

let cli = philomena::Client::new(
    String::from("https://furbooru.org/"),
    user_agent,
    std::env::var("API_TOKEN").expect("API_TOKEN must be set"),
).unwrap();
```

Set the environment variables `API_USERNAME` and `API_TOKEN` to your
Furbooru/Derpibooru username and API token respectively. Adding the username
associated with your bot to each request can help the booru staff when your bot
does unwanted things like violating rate limits.

Requests that fail with an error response from the server return an [`ApiError`],
which can be recovered from the returned [`anyhow::Error`] with
[`downcast_ref`](anyhow::Error::downcast_ref).
*/

pub mod comment;
pub mod error;
pub mod filter;
pub mod firehose;
pub mod forum;
pub mod gallery;
pub mod image;
pub mod oembed;
pub mod post;
pub mod profile;
pub mod tag;
pub mod topic;

pub use anyhow::Result;

pub use comment::{Comment, CommentSearchResponse};
pub use error::ApiError;
pub use filter::{Filter, FilterListResponse};
pub use firehose::{FirehoseAdaptor, Message};
pub use forum::{Forum, ForumListResponse};
pub use gallery::{Gallery, GallerySearchResponse};
pub use image::{
    DeletedImages, Image, ImageFormat, ImageInput, ImageMeta, ImageResponse, ImageSearch,
    ImageSearchResponse, Intensities, Interaction, InteractionType, InteractionValue, MimeType,
    Representations, ReverseSearch, SortDirection, SortField,
};
pub use oembed::Oembed;
pub use post::{Post, PostSearchResponse};
pub use profile::{ArtistLink, Award, LinkState, Profile, Role};
pub use tag::{DnpEntry, Tag, TagCategory, TagSearchResponse};
pub use topic::{Topic, TopicListResponse};

use serde::{Serialize, de::DeserializeOwned};

pub struct Client {
    pub(crate) cli: reqwest::Client,
    token: String,
    api_base: String,
    user_agent: String,
}

static APP_USER_AGENT: &str = concat!(
    "library",
    "/",
    env!("CARGO_PKG_NAME"),
    "/",
    env!("CARGO_PKG_VERSION"),
    " +https://github.com/philomena-dev/philomena-rs",
);

/// Page selection for list and search endpoints.
///
/// The default lets the server decide, which means the first page with 25
/// results.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Pagination {
    /// The page to fetch, starting at 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    /// The number of results per page, between 1 and 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_page: Option<u32>,
}

impl Pagination {
    /// Select the page to fetch, starting at 1.
    pub fn page(mut self, page: u32) -> Self {
        self.page = Some(page);
        self
    }

    /// Select the number of results per page, between 1 and 50.
    pub fn per_page(mut self, per_page: u32) -> Self {
        self.per_page = Some(per_page);
        self
    }
}

impl Client {
    /// Create a new client targeting an arbitrary Philomena instance.
    ///
    /// Pass an empty `token` to use the API anonymously. Uploads and the
    /// per-user endpoints require a token.
    pub fn new<T: Into<String>>(api_base: T, user_agent: T, token: T) -> reqwest::Result<Self> {
        let user_agent = format!("{} {}", user_agent.into(), APP_USER_AGENT);
        let cli = reqwest::Client::builder().user_agent(&user_agent).build()?;
        let cli = Client {
            cli,
            token: token.into(),
            api_base: api_base.into(),
            user_agent,
        };
        Ok(cli)
    }

    /// The URL of the path made of `segments` under the instance's base URL.
    /// Each segment is percent-encoded.
    pub(crate) fn url(&self, segments: &[&str]) -> Result<url::Url> {
        let mut url = url::Url::parse(&self.api_base)?;
        url.path_segments_mut()
            .map_err(|()| anyhow::anyhow!("{} cannot be a base URL", self.api_base))?
            .pop_if_empty()
            .extend(segments);
        Ok(url)
    }

    /// Build a request to the path made of `segments` under the instance's base
    /// URL, authenticated with the API key if there is one. Each segment is
    /// percent-encoded.
    pub(crate) fn request(
        &self,
        method: reqwest::Method,
        segments: &[&str],
    ) -> Result<reqwest::RequestBuilder> {
        let req = self.cli.request(method, self.url(segments)?);
        if self.token.is_empty() {
            Ok(req)
        } else {
            Ok(req.query(&[("key", &self.token)]))
        }
    }

    /// Build a request to the JSON API endpoint at `/api/v1/json/{segments}`.
    pub(crate) fn json_api(
        &self,
        method: reqwest::Method,
        segments: &[&str],
    ) -> Result<reqwest::RequestBuilder> {
        self.request(method, &[&["api", "v1", "json"], segments].concat())
    }

    /// GET the JSON API endpoint at `/api/v1/json/{segments}` with `query`
    /// appended to the query string.
    pub(crate) async fn get<T: DeserializeOwned>(
        &self,
        segments: &[&str],
        query: &impl Serialize,
    ) -> Result<T> {
        fetch(self.json_api(reqwest::Method::GET, segments)?.query(query)).await
    }

    /// GET the JSON API search endpoint at `/api/v1/json/{segments}` with the
    /// query `q`.
    pub(crate) async fn search<T: DeserializeOwned>(
        &self,
        segments: &[&str],
        q: &str,
        page: Pagination,
    ) -> Result<T> {
        let req = self
            .json_api(reqwest::Method::GET, segments)?
            .query(&[("q", q)])
            .query(&page);
        fetch(req).await
    }
}

/// Send `req`, turning unsuccessful responses into an [`ApiError`].
pub(crate) async fn send(req: reqwest::RequestBuilder) -> Result<reqwest::Response> {
    let resp = req.send().await?;
    let status = resp.status();
    if status.is_success() {
        return Ok(resp);
    }

    let body = resp.text().await.unwrap_or_default();
    Err(ApiError::new(status, body).into())
}

/// Send `req` and deserialize the JSON response body.
pub(crate) async fn fetch<T: DeserializeOwned>(req: reqwest::RequestBuilder) -> Result<T> {
    Ok(send(req).await?.json().await?)
}

#[cfg(test)]
pub(crate) mod tests {
    use httptest::{Expectation, Server, matchers::*, responders::*};

    /// Start a mock server that answers one request matching `matcher` with the
    /// JSON in `body`, and a client pointed at it.
    pub(crate) fn mock(
        matcher: impl Matcher<httptest::http::Request<httptest::bytes::Bytes>> + 'static,
        body: &[u8],
    ) -> (Server, crate::Client) {
        let _ = pretty_env_logger::try_init();
        let data: serde_json::Value = serde_json::from_slice(body).unwrap();
        let server = Server::run();
        server.expect(Expectation::matching(matcher).respond_with(json_encoded(data)));

        let api_base: &str = &format!("{}", server.url("/"));
        let cli = crate::Client::new(api_base, "test", "42069").unwrap();
        (server, cli)
    }

    #[tokio::test]
    async fn basic() {
        let _ = pretty_env_logger::try_init();

        let server = Server::run();
        server.expect(
            Expectation::matching(all_of![
                request::method_path("GET", "/foo%20bar/baz"),
                request::query(url_decoded(contains(("key", "42069")))),
            ])
            .respond_with(status_code(200)),
        );

        let api_base: &str = &format!("{}", server.url("/"));
        let cli = super::Client::new(api_base, "test", "42069").unwrap();
        let resp = cli
            .request(reqwest::Method::GET, &["foo bar", "baz"])
            .unwrap()
            .send()
            .await
            .unwrap();

        assert_eq!(200, resp.status().as_u16());
    }

    #[tokio::test]
    async fn anonymous() {
        let _ = pretty_env_logger::try_init();

        let server = Server::run();
        server.expect(
            Expectation::matching(all_of![
                request::method_path("GET", "/foo"),
                request::query(url_decoded(not(contains(key("key"))))),
            ])
            .respond_with(status_code(200)),
        );

        let api_base: &str = &format!("{}", server.url("/"));
        let cli = super::Client::new(api_base, "test", "").unwrap();
        let resp = cli
            .request(reqwest::Method::GET, &["foo"])
            .unwrap()
            .send()
            .await
            .unwrap();

        assert_eq!(200, resp.status().as_u16());
    }

    #[tokio::test]
    async fn not_found() {
        let _ = pretty_env_logger::try_init();

        let server = Server::run();
        server.expect(
            Expectation::matching(request::method_path("GET", "/api/v1/json/comments/1"))
                .respond_with(
                    status_code(404)
                        .body(r#"{"error":"Not found"}"#)
                        .insert_header("content-type", "application/json"),
                ),
        );

        let api_base: &str = &format!("{}", server.url("/"));
        let cli = super::Client::new(api_base, "test", "42069").unwrap();
        let err = cli.comment(1).await.unwrap_err();

        assert_eq!(
            err.downcast_ref::<crate::ApiError>(),
            Some(&crate::ApiError::Message {
                status: reqwest::StatusCode::NOT_FOUND,
                error: "Not found".into(),
            })
        );
    }
}
