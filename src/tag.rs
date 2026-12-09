use crate::{Pagination, Result};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct TagResponse {
    tag: Tag,
}

/// A page of tags.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TagSearchResponse {
    pub tags: Vec<Tag>,
    /// The total number of tags matching the query.
    pub total: i64,
}

/// A tag.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tag {
    /// The tag's ID.
    pub id: i64,
    /// The name of the tag.
    pub name: String,
    /// The slug for the tag.
    pub slug: String,
    /// The long description for the tag.
    pub description: String,
    /// The short description for the tag.
    pub short_description: Option<String>,
    /// The number of images with the tag.
    pub images: i64,
    /// The spoiler image for the tag.
    pub spoiler_image_uri: Option<String>,
    /// The namespace of the tag.
    pub namespace: Option<String>,
    /// The name of the tag in its namespace.
    pub name_in_namespace: Option<String>,
    /// The category of the tag.
    pub category: Option<TagCategory>,
    /// The slug of the tag this tag is aliased to, if any.
    pub aliased_tag: Option<String>,
    /// The slugs of the tags aliased to this tag.
    pub aliases: Vec<String>,
    /// The slugs of the tags this tag implies.
    pub implied_tags: Vec<String>,
    /// The slugs of the tags this tag is implied by.
    pub implied_by_tags: Vec<String>,
    /// The do-not-post entries claimed on the tag.
    pub dnp_entries: Vec<DnpEntry>,
}

/// The category of a tag.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum TagCategory {
    Character,
    ContentFanmade,
    ContentOfficial,
    Error,
    Oc,
    Origin,
    Rating,
    Species,
    Spoiler,
    /// A category that is not in the API specification.
    #[serde(untagged)]
    Other(String),
}

/// A do-not-post list entry.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DnpEntry {
    pub id: i64,
    /// The type of restriction.
    pub dnp_type: String,
    /// The conditions attached to the restriction.
    pub conditions: String,
    /// The reason for the restriction, unless it is hidden.
    pub reason: Option<String>,
    pub created_at: String,
}

/// Turn a tag name into the slug Philomena identifies it by in URLs, such as
/// `artist-colon-atryl` for `artist:atryl`.
pub fn slug(name: &str) -> String {
    name.replace('-', "-dash-")
        .replace('/', "-fwslash-")
        .replace('\\', "-bwslash-")
        .replace(':', "-colon-")
        .replace('.', "-dot-")
        .replace('+', "-plus-")
        .replace(' ', "+")
}

impl crate::Client {
    /// Get a tag by its name.
    pub async fn tag<T: AsRef<str>>(&self, name: T) -> Result<Tag> {
        let resp: TagResponse = self.get(&["tags", &slug(name.as_ref())], &()).await?;
        Ok(resp.tag)
    }

    /// Search for tags. Results are sorted by image count, highest first.
    pub async fn tag_search<T: AsRef<str>>(
        &self,
        q: T,
        page: Pagination,
    ) -> Result<TagSearchResponse> {
        self.search(&["search", "tags"], q.as_ref(), page).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::mock;
    use httptest::matchers::*;

    #[test]
    fn slugs() {
        assert_eq!(slug("artist:atryl"), "artist-colon-atryl");
        assert_eq!(slug("my little pony"), "my+little+pony");
        assert_eq!(slug("g-4/5.0+"), "g-dash-4-fwslash-5-dot-0-plus-");
    }

    #[tokio::test]
    async fn tag_name() {
        let (_server, cli) = mock(
            request::method_path("GET", "/api/v1/json/tags/artist-colon-atryl"),
            include_bytes!("../testdata/tag_artist-colon-atryl.json"),
        );
        let tag = cli.tag("artist:atryl").await.unwrap();
        assert_eq!(tag.category, Some(TagCategory::Origin));
    }

    #[tokio::test]
    async fn tag_search() {
        let (_server, cli) = mock(
            all_of![
                request::method_path("GET", "/api/v1/json/search/tags"),
                request::query(url_decoded(all_of![
                    contains(("q", "orca")),
                    contains(("page", "3")),
                ])),
            ],
            include_bytes!("../testdata/search_tags.json"),
        );
        let resp = cli
            .tag_search("orca", Pagination::default().page(3))
            .await
            .unwrap();
        assert!(!resp.tags.is_empty());
    }
}
