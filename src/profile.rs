use crate::Result;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct ProfileResponse {
    user: Profile,
}

/// A user's profile.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    /// The ID of the user.
    pub id: i64,
    /// The name of the user.
    pub name: String,
    /// The slug of the user.
    pub slug: String,
    /// The role of the user.
    pub role: Role,
    /// The description (bio) of the user.
    pub description: Option<String>,
    /// The URL of the user's avatar. `None` if the avatar is not set.
    pub avatar_url: Option<String>,
    /// The creation time, in UTC, of the user.
    pub created_at: String,
    /// The number of comments the user has made.
    pub comments_count: i64,
    /// The number of images the user has uploaded.
    pub uploads_count: i64,
    /// The number of forum posts the user has made.
    pub posts_count: i64,
    /// The number of forum topics the user has made.
    pub topics_count: i64,
    /// The public links the user has registered.
    pub links: Vec<ArtistLink>,
    /// The awards (badges) of the user.
    pub awards: Vec<Award>,
}

/// The role of a user.
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Role {
    #[default]
    User,
    Assistant,
    Moderator,
    Admin,
    /// A role that is not in the API specification.
    #[serde(untagged)]
    Other(String),
}

/// A link between a user and an artist tag.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArtistLink {
    /// The ID of the user who owns the link.
    pub user_id: i64,
    /// The creation time, in UTC, of the link.
    pub created_at: String,
    /// The state of the link.
    pub state: LinkState,
    /// The ID of the tag the link is for. `None` if no tag is linked.
    pub tag_id: Option<i64>,
}

/// The verification state of an [`ArtistLink`].
#[derive(Default, Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum LinkState {
    #[default]
    Unverified,
    LinkVerified,
    Contacted,
    Verified,
    Rejected,
    /// A state that is not in the API specification.
    #[serde(untagged)]
    Other(String),
}

/// A badge awarded to a user.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Award {
    /// The ID of the badge the award is derived from.
    pub id: i64,
    /// The title of the award.
    pub title: String,
    /// The URL of the award's image.
    pub image_url: String,
    /// The label of the award.
    pub label: Option<String>,
    /// The time, in UTC, when the award was given.
    pub awarded_on: String,
}

impl crate::Client {
    /// Get a user's profile by ID.
    pub async fn profile(&self, id: u64) -> Result<Profile> {
        let resp: ProfileResponse = self.get(&["profiles", &id.to_string()], &()).await?;
        Ok(resp.user)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::mock;
    use httptest::matchers::*;

    #[tokio::test]
    async fn profile() {
        let (_server, cli) = mock(
            request::method_path("GET", "/api/v1/json/profiles/237"),
            include_bytes!("../testdata/profile_237.json"),
        );
        let profile = cli.profile(237).await.unwrap();
        assert_eq!(profile.role, Role::User);
        assert_eq!(profile.links[0].state, LinkState::Verified);
    }
}
