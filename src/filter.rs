use crate::{Pagination, Result};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct FilterResponse {
    filter: Filter,
}

/// A page of filters.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilterListResponse {
    pub filters: Vec<Filter>,
    /// The total number of filters.
    pub total: i64,
}

/// An image filter.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Filter {
    /// The ID of the filter.
    pub id: i64,
    /// The name of the filter.
    pub name: String,
    /// The description of the filter.
    pub description: String,
    /// Whether the filter is public. Public filters are usable by anyone.
    pub public: bool,
    /// Whether the filter is a system filter. System filters are usable by
    /// anyone and don't belong to a user.
    pub system: bool,
    /// The number of users employing the filter.
    pub user_count: i64,
    /// The ID of the user the filter belongs to. `None` for system filters.
    pub user_id: Option<i64>,
    /// The IDs of the tags the filter hides.
    pub hidden_tag_ids: Vec<i64>,
    /// The IDs of the tags the filter spoilers.
    pub spoilered_tag_ids: Vec<i64>,
    /// The complex hidden filter.
    pub hidden_complex: Option<String>,
    /// The complex spoilered filter.
    pub spoilered_complex: Option<String>,
}

impl crate::Client {
    /// Get a filter by ID. Only public filters, system filters and the
    /// authenticated user's own filters are visible.
    pub async fn filter(&self, id: u64) -> Result<Filter> {
        let resp: FilterResponse = self.get(&["filters", &id.to_string()], &()).await?;
        Ok(resp.filter)
    }

    /// Get the site-provided system filters.
    pub async fn system_filters(&self, page: Pagination) -> Result<FilterListResponse> {
        self.get(&["filters", "system"], &page).await
    }

    /// Get the authenticated user's filters. Requires an API key.
    pub async fn user_filters(&self, page: Pagination) -> Result<FilterListResponse> {
        self.get(&["filters", "user"], &page).await
    }

    /// Search the filters visible to the user: public filters, system filters
    /// and the authenticated user's own filters. Results are sorted by name.
    pub async fn filter_search<T: AsRef<str>>(
        &self,
        q: T,
        page: Pagination,
    ) -> Result<FilterListResponse> {
        self.search(&["search", "filters"], q.as_ref(), page).await
    }
}

#[cfg(test)]
mod tests {
    use crate::Pagination;
    use crate::tests::mock;
    use httptest::matchers::*;

    #[tokio::test]
    async fn filter() {
        let (_server, cli) = mock(
            request::method_path("GET", "/api/v1/json/filters/1"),
            include_bytes!("../testdata/filter_1.json"),
        );
        cli.filter(1).await.unwrap();
    }

    #[tokio::test]
    async fn system_filters() {
        let (_server, cli) = mock(
            request::method_path("GET", "/api/v1/json/filters/system"),
            include_bytes!("../testdata/filters_system.json"),
        );
        cli.system_filters(Pagination::default()).await.unwrap();
    }

    #[tokio::test]
    async fn user_filters() {
        let (_server, cli) = mock(
            request::method_path("GET", "/api/v1/json/filters/user"),
            include_bytes!("../testdata/filters_system.json"),
        );
        cli.user_filters(Pagination::default()).await.unwrap();
    }

    #[tokio::test]
    async fn filter_search() {
        let (_server, cli) = mock(
            all_of![
                request::method_path("GET", "/api/v1/json/search/filters"),
                request::query(url_decoded(contains(("q", "name:default")))),
            ],
            include_bytes!("../testdata/filters_system.json"),
        );
        cli.filter_search("name:default", Pagination::default())
            .await
            .unwrap();
    }
}
