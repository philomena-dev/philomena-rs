use crate::{Pagination, Result};
use serde::{Deserialize, Serialize};

/// A page of forums.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForumListResponse {
    pub forums: Vec<Forum>,
    /// The total number of forums.
    pub total: i64,
}

#[derive(Deserialize)]
struct ForumResponse {
    forum: Forum,
}

/// A discussion forum.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Forum {
    /// The forum's name.
    pub name: String,
    /// The forum's short name, which identifies it.
    pub short_name: String,
    /// The forum's description.
    pub description: String,
    /// The number of topics in the forum.
    pub topic_count: i64,
    /// The number of posts in the forum.
    pub post_count: i64,
}

impl crate::Client {
    /// Get the publicly accessible forums, sorted by name.
    pub async fn forums(&self, page: Pagination) -> Result<ForumListResponse> {
        self.get(&["forums"], &page).await
    }

    /// Get a forum by its short name.
    pub async fn forum<T: AsRef<str>>(&self, short_name: T) -> Result<Forum> {
        let resp: ForumResponse = self.get(&["forums", short_name.as_ref()], &()).await?;
        Ok(resp.forum)
    }
}

#[cfg(test)]
mod tests {
    use crate::Pagination;
    use crate::tests::mock;
    use httptest::matchers::*;

    #[tokio::test]
    async fn forums() {
        let (_server, cli) = mock(
            request::method_path("GET", "/api/v1/json/forums"),
            include_bytes!("../testdata/forums.json"),
        );
        cli.forums(Pagination::default()).await.unwrap();
    }

    #[tokio::test]
    async fn forum() {
        let (_server, cli) = mock(
            request::method_path("GET", "/api/v1/json/forums/dis"),
            include_bytes!("../testdata/forum_dis.json"),
        );
        cli.forum("dis").await.unwrap();
    }
}
