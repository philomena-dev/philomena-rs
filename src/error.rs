use reqwest::StatusCode;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt;

/// An unsuccessful response from the API.
///
/// Methods on [`Client`](crate::Client) return this inside their
/// [`anyhow::Error`] when the server answers with an error status. Get it back
/// with [`downcast_ref`](anyhow::Error::downcast_ref).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ApiError {
    /// A response with an `{"error": "..."}` body: the resource does not exist
    /// or is not visible (404), the search query could not be parsed (400), or
    /// an image was uploaded within 5 seconds of the last one (429).
    Message { status: StatusCode, error: String },
    /// An image upload failed validation (400). Maps each invalid field to its
    /// error messages.
    Validation {
        status: StatusCode,
        errors: BTreeMap<String, Vec<String>>,
    },
    /// Any other unsuccessful response, with its raw body. This includes the
    /// anti-bot challenge page (501, `text/html`), after which clients must back
    /// off for at least 5 seconds, and IP blocks (500, empty body), after which
    /// clients must back off for at least 15 minutes.
    Http { status: StatusCode, body: String },
}

#[derive(Deserialize)]
struct ErrorMessage {
    error: String,
}

#[derive(Deserialize)]
struct ValidationErrors {
    errors: BTreeMap<String, Vec<String>>,
}

impl ApiError {
    pub(crate) fn new(status: StatusCode, body: String) -> Self {
        if let Ok(ValidationErrors { errors }) = serde_json::from_str(&body) {
            ApiError::Validation { status, errors }
        } else if let Ok(ErrorMessage { error }) = serde_json::from_str(&body) {
            ApiError::Message { status, error }
        } else {
            ApiError::Http { status, body }
        }
    }

    /// The HTTP status of the response.
    pub fn status(&self) -> StatusCode {
        match self {
            ApiError::Message { status, .. }
            | ApiError::Validation { status, .. }
            | ApiError::Http { status, .. } => *status,
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApiError::Message { status, error } => write!(f, "{status}: {error}"),
            ApiError::Validation { status, errors } => {
                write!(f, "{status}: validation failed")?;
                for (field, messages) in errors {
                    write!(f, "; {field}: {}", messages.join(", "))?;
                }
                Ok(())
            }
            ApiError::Http { status, .. } => write!(f, "{status}"),
        }
    }
}

impl std::error::Error for ApiError {}

#[cfg(test)]
mod tests {
    use super::ApiError;
    use reqwest::StatusCode;

    #[test]
    fn parse() {
        let err = ApiError::new(
            StatusCode::BAD_REQUEST,
            r#"{"errors":{"tag_input":["must contain at least 3 tags"]}}"#.into(),
        );
        assert_eq!(
            err,
            ApiError::Validation {
                status: StatusCode::BAD_REQUEST,
                errors: [(
                    "tag_input".into(),
                    vec!["must contain at least 3 tags".into()]
                )]
                .into(),
            }
        );
        assert_eq!(
            err.to_string(),
            "400 Bad Request: validation failed; tag_input: must contain at least 3 tags"
        );

        let err = ApiError::new(
            StatusCode::BAD_REQUEST,
            r#"{"error":"Expected a term"}"#.into(),
        );
        assert_eq!(
            err,
            ApiError::Message {
                status: StatusCode::BAD_REQUEST,
                error: "Expected a term".into(),
            }
        );

        let err = ApiError::new(StatusCode::NOT_IMPLEMENTED, "<html></html>".into());
        assert_eq!(err.status(), StatusCode::NOT_IMPLEMENTED);
        assert!(matches!(err, ApiError::Http { .. }));
    }
}
