use crate::{Pagination, Result};
use serde::{Deserialize, Serialize};

/// A page of forum topics.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TopicListResponse {
    pub topics: Vec<Topic>,
    /// The total number of topics in the forum.
    pub total: i64,
}

#[derive(Deserialize)]
struct TopicResponse {
    topic: Topic,
}

/// A forum topic.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Topic {
    /// The topic's slug, which identifies it.
    pub slug: String,
    /// The topic's title.
    pub title: String,
    /// The number of posts in the topic.
    pub post_count: i64,
    /// The number of views the topic has received.
    pub view_count: i64,
    /// Whether the topic is sticky.
    pub sticky: bool,
    /// The time, in UTC, when the last reply was made.
    pub last_replied_to_at: Option<String>,
    /// Whether the topic is locked.
    pub locked: bool,
    /// The ID of the user who made the topic. `None` if posted anonymously.
    pub user_id: Option<i64>,
    /// The name of the user who made the topic.
    pub author: String,
}

impl crate::Client {
    /// Get the topics in a forum: sticky topics first, then the most recently
    /// replied to.
    pub async fn topics<T: AsRef<str>>(
        &self,
        forum: T,
        page: Pagination,
    ) -> Result<TopicListResponse> {
        self.get(&["forums", forum.as_ref(), "topics"], &page).await
    }

    /// Get a topic in a forum by its slug.
    pub async fn topic<T: AsRef<str>>(&self, forum: T, topic: T) -> Result<Topic> {
        let resp: TopicResponse = self
            .get(&["forums", forum.as_ref(), "topics", topic.as_ref()], &())
            .await?;
        Ok(resp.topic)
    }
}

#[cfg(test)]
mod tests {
    use crate::Pagination;
    use crate::tests::mock;
    use httptest::matchers::*;

    #[tokio::test]
    async fn topic() {
        let (_server, cli) = mock(
            request::method_path(
                "GET",
                "/api/v1/json/forums/dis/topics/ask-the-mods-anything",
            ),
            include_bytes!("../testdata/forum_dis_topic_amamods.json"),
        );
        cli.topic("dis", "ask-the-mods-anything").await.unwrap();
    }

    #[tokio::test]
    async fn topics() {
        let (_server, cli) = mock(
            all_of![
                request::method_path("GET", "/api/v1/json/forums/dis/topics"),
                request::query(url_decoded(contains(("page", "2")))),
            ],
            include_bytes!("../testdata/forum_dis_topics.json"),
        );
        let resp = cli
            .topics("dis", Pagination::default().page(2))
            .await
            .unwrap();
        assert_eq!(resp.topics[1].user_id, None);
    }
}
