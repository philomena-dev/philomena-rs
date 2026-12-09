use crate::{Pagination, Result};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub(crate) struct CommentResponse {
    pub comment: Comment,
}

/// A page of comments.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommentSearchResponse {
    pub comments: Vec<Comment>,
    /// The total number of comments matching the query.
    pub total: i64,
}

/// A comment on an image. If the comment or its image has been deleted, the
/// content fields are `None`.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Comment {
    /// The comment's ID.
    pub id: i64,
    /// The ID of the image the comment belongs to.
    pub image_id: i64,
    /// The ID of the user the comment belongs to. `None` if posted anonymously.
    pub user_id: Option<i64>,
    /// The comment's author.
    pub author: Option<String>,
    /// The URL of the author's avatar. May be a link to the CDN path, or a
    /// `data:` URI.
    pub avatar: Option<String>,
    /// The comment text.
    pub body: Option<String>,
    /// The creation time, in UTC, of the comment.
    pub created_at: Option<String>,
    /// The time, in UTC, the comment was last updated at.
    pub updated_at: Option<String>,
    /// The time, in UTC, the comment was last edited at, if it was edited.
    pub edited_at: Option<String>,
    /// The edit reason for the comment, if one was provided.
    pub edit_reason: Option<String>,
}

impl crate::Client {
    /// Get a comment by ID.
    pub async fn comment(&self, id: u64) -> Result<Comment> {
        let resp: CommentResponse = self.get(&["comments", &id.to_string()], &()).await?;
        Ok(resp.comment)
    }

    /// Search for comments. Results are sorted by creation time, newest first.
    pub async fn comment_search<T: AsRef<str>>(
        &self,
        q: T,
        page: Pagination,
    ) -> Result<CommentSearchResponse> {
        self.search(&["search", "comments"], q.as_ref(), page).await
    }
}

#[cfg(test)]
mod tests {
    use crate::Pagination;
    use crate::tests::mock;
    use httptest::matchers::*;

    #[tokio::test]
    async fn comment() {
        let (_server, cli) = mock(
            request::method_path("GET", "/api/v1/json/comments/1"),
            include_bytes!("../testdata/comment_1.json"),
        );
        cli.comment(1).await.unwrap();
    }

    #[tokio::test]
    async fn comment_search() {
        let (_server, cli) = mock(
            all_of![
                request::method_path("GET", "/api/v1/json/search/comments"),
                request::query(url_decoded(contains(("q", "*")))),
            ],
            include_bytes!("../testdata/search_comments.json"),
        );
        cli.comment_search("*", Pagination::default())
            .await
            .unwrap();
    }
}
