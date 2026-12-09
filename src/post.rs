use crate::{Pagination, Result};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct PostResponse {
    post: Post,
}

/// A page of forum posts.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PostSearchResponse {
    pub posts: Vec<Post>,
    /// The total number of posts.
    pub total: i64,
}

/// A forum post. If the post or its topic has been deleted, the content fields
/// are `None`.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Post {
    /// The post's ID.
    pub id: i64,
    /// The ID of the user the post belongs to. `None` if posted anonymously.
    pub user_id: Option<i64>,
    /// The post's author.
    pub author: Option<String>,
    /// The URL of the author's avatar. May be a link to the CDN path, or a
    /// `data:` URI.
    pub avatar: Option<String>,
    /// The post text.
    pub body: Option<String>,
    /// The creation time, in UTC, of the post.
    pub created_at: Option<String>,
    /// The time, in UTC, the post was last updated at.
    pub updated_at: Option<String>,
    /// The time, in UTC, the post was last edited at, if it was edited.
    pub edited_at: Option<String>,
    /// The edit reason for the post.
    pub edit_reason: Option<String>,
}

impl crate::Client {
    /// Get a forum post by ID.
    pub async fn post(&self, id: u64) -> Result<Post> {
        let resp: PostResponse = self.get(&["posts", &id.to_string()], &()).await?;
        Ok(resp.post)
    }

    /// Search for forum posts. Results are sorted by creation time, newest first.
    pub async fn post_search<T: AsRef<str>>(
        &self,
        q: T,
        page: Pagination,
    ) -> Result<PostSearchResponse> {
        self.search(&["search", "posts"], q.as_ref(), page).await
    }

    /// Get a page of the posts in a topic, in topic order.
    ///
    /// If `post_id` is given, the page containing that post is returned instead
    /// of the page selected by `page`. The response's `total` is the topic's
    /// post count.
    pub async fn forum_thread<T: AsRef<str>>(
        &self,
        forum: T,
        topic: T,
        post_id: Option<u64>,
        page: Pagination,
    ) -> Result<PostSearchResponse> {
        #[derive(Serialize)]
        struct Query {
            #[serde(skip_serializing_if = "Option::is_none")]
            post_id: Option<u64>,
            #[serde(flatten)]
            page: Pagination,
        }

        self.get(
            &["forums", forum.as_ref(), "topics", topic.as_ref(), "posts"],
            &Query { post_id, page },
        )
        .await
    }

    /// Get a post in a topic by ID.
    pub async fn topic_post<T: AsRef<str>>(&self, forum: T, topic: T, id: u64) -> Result<Post> {
        let resp: PostResponse = self
            .get(
                &[
                    "forums",
                    forum.as_ref(),
                    "topics",
                    topic.as_ref(),
                    "posts",
                    &id.to_string(),
                ],
                &(),
            )
            .await?;
        Ok(resp.post)
    }
}

#[cfg(test)]
mod tests {
    use crate::Pagination;
    use crate::tests::mock;
    use httptest::matchers::*;

    #[tokio::test]
    async fn post() {
        let (_server, cli) = mock(
            request::method_path("GET", "/api/v1/json/posts/1002"),
            include_bytes!("../testdata/post_1002.json"),
        );
        cli.post(1002).await.unwrap();
    }

    #[tokio::test]
    async fn post_search() {
        let (_server, cli) = mock(
            request::method_path("GET", "/api/v1/json/search/posts"),
            include_bytes!("../testdata/search_posts.json"),
        );
        cli.post_search("*", Pagination::default()).await.unwrap();
    }

    #[tokio::test]
    async fn thread() {
        let (_server, cli) = mock(
            all_of![
                request::method_path(
                    "GET",
                    "/api/v1/json/forums/dis/topics/ask-the-mods-anything/posts",
                ),
                request::query(url_decoded(all_of![
                    contains(("post_id", "1002")),
                    contains(("per_page", "50")),
                ])),
            ],
            include_bytes!("../testdata/forum_dis_thread_amamods.json"),
        );
        cli.forum_thread(
            "dis",
            "ask-the-mods-anything",
            Some(1002),
            Pagination::default().per_page(50),
        )
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn topic_post() {
        let (_server, cli) = mock(
            request::method_path(
                "GET",
                "/api/v1/json/forums/dis/topics/ask-the-mods-anything/posts/1002",
            ),
            include_bytes!("../testdata/post_1002.json"),
        );
        cli.topic_post("dis", "ask-the-mods-anything", 1002)
            .await
            .unwrap();
    }
}
