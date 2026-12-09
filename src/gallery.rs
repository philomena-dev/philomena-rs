use crate::{Pagination, Result};
use serde::{Deserialize, Serialize};

/// A page of galleries.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GallerySearchResponse {
    pub galleries: Vec<Gallery>,
    /// The total number of galleries matching the query.
    pub total: i64,
}

/// A gallery of images.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gallery {
    /// The gallery's ID.
    pub id: i64,
    /// The gallery's title.
    pub title: String,
    /// The ID of the gallery's cover image.
    pub thumbnail_id: i64,
    /// The gallery's spoiler warning.
    pub spoiler_warning: Option<String>,
    /// The gallery's description.
    pub description: Option<String>,
    /// The name of the gallery's creator.
    pub creator: Option<String>,
    /// The ID of the gallery's creator.
    pub creator_id: Option<i64>,
}

impl crate::Client {
    /// Search for galleries. Results are sorted by creation time, newest first.
    pub async fn gallery_search<T: AsRef<str>>(
        &self,
        q: T,
        page: Pagination,
    ) -> Result<GallerySearchResponse> {
        self.search(&["search", "galleries"], q.as_ref(), page)
            .await
    }
}

#[cfg(test)]
mod tests {
    use crate::Pagination;
    use crate::tests::mock;
    use httptest::matchers::*;

    #[tokio::test]
    async fn gallery_search() {
        let (_server, cli) = mock(
            all_of![
                request::method_path("GET", "/api/v1/json/search/galleries"),
                request::query(url_decoded(contains(("q", "title:*orca*")))),
            ],
            include_bytes!("../testdata/search_galleries.json"),
        );
        let resp = cli
            .gallery_search("title:*orca*", Pagination::default())
            .await
            .unwrap();
        assert_eq!(resp.galleries[0].creator, None);
    }
}
