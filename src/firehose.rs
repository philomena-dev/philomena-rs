use crate::comment::CommentResponse;
use crate::image::ImageResponse;
use crate::{Client, Comment, Forum, Image, Post, Result, Topic};
use async_trait::async_trait;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::{self, client::IntoClientRequest, http::HeaderValue};

// Phoenix channel messages are `[join_ref, ref, topic, event, payload]`.
const JOIN_EVENT: &str = r#"["0", "0", "firehose", "phx_join", {}]"#;
const HEARTBEAT_EVENT: &str = r#"[null, "1", "phoenix", "heartbeat", {}]"#;

/// How often to send heartbeats. Phoenix closes sockets that have not sent one in
/// 60 seconds.
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(30);

/// This trait contains a series of hooks that will be called in response to various
/// firehose events.
///
/// You do not need to implement all of these hooks, just implement the ones that are
/// important for your application.
#[async_trait]
pub trait FirehoseAdaptor {
    /// This responds to the `image:create` event, which fires when a new image is created.
    async fn image_created(&self, _img: Image) -> Result<()> {
        Ok(())
    }

    /// This responds to the `image:description_update` event, which fires when the
    /// description of an image is updated.
    async fn image_description_updated(
        &self,
        _image_id: u64,
        _added: String,
        _removed: String,
    ) -> Result<()> {
        Ok(())
    }

    /// This responds to the `image:process` event, which fires after an image is
    /// finished processing.
    async fn image_processed(&self, _id: u64) -> Result<()> {
        Ok(())
    }

    /// This responds to the `image:source_update` event, which fires after the source
    /// of an image is updated.
    async fn image_source_updated(
        &self,
        _id: u64,
        _added: Vec<String>,
        _removed: Vec<String>,
    ) -> Result<()> {
        Ok(())
    }

    /// This responds to the `image:tag_update` event, which fires after the tags of
    /// an image have been updated.
    async fn image_tag_updated(
        &self,
        _id: u64,
        _added: Vec<String>,
        _removed: Vec<String>,
    ) -> Result<()> {
        Ok(())
    }

    /// This responds to the `image:update` event, which fires after an image has been
    /// updated.
    async fn image_updated(&self, _img: Image) -> Result<()> {
        Ok(())
    }

    /// This responds to the `comment:create` event, which fires after a comment has been
    /// created.
    async fn comment_created(&self, _cmt: Comment) -> Result<()> {
        Ok(())
    }

    /// This responds to the `comment:update` event, which fires after a comment has been
    /// updated.
    async fn comment_updated(&self, _cmt: Comment) -> Result<()> {
        Ok(())
    }

    /// This responds to the `post:create` event, which fires after a forum post has been
    /// created.
    async fn post_created(&self, _frm: Forum, _top: Topic, _pst: Post) -> Result<()> {
        Ok(())
    }

    /// This responds to the `image:batch_tag_update` event, which fires after tags have
    /// been added to or removed from many images at once.
    async fn image_batch_tag_updated(
        &self,
        _ids: Vec<u64>,
        _added: Vec<String>,
        _removed: Vec<String>,
    ) -> Result<()> {
        Ok(())
    }

    /// This responds to the `image:merge` event, which fires after an image has been
    /// merged into another image as a duplicate. `img` is now hidden and only has the
    /// fields of a deleted image.
    async fn image_merged(&self, _img: Image, _duplicate_of: Image) -> Result<()> {
        Ok(())
    }
}

/// A firehose event.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
// Each message is built once per event and consumed right away, so its size does
// not matter, and boxing the images would only make them harder to use.
#[allow(clippy::large_enum_variant)]
pub enum Message {
    /// `comment:create`: a comment has been created.
    CommentCreate(Comment),
    /// `comment:update`: a comment has been updated.
    CommentUpdate(Comment),
    /// `image:create`: an image has been created.
    ImageCreate(Image),
    /// `image:update`: an image has been updated.
    ImageUpdate(Image),
    /// `image:process`: an image has finished processing.
    ImageProcess { image_id: u64 },
    /// `image:description_update`: the description of an image has been updated.
    /// `added` is the new description and `removed` the old one.
    ImageDescriptionUpdate {
        image_id: u64,
        added: String,
        removed: String,
    },
    /// `image:source_update`: sources have been added to or removed from an image.
    ImageSourceUpdate {
        image_id: u64,
        added: Vec<String>,
        removed: Vec<String>,
    },
    /// `image:tag_update`: tags have been added to or removed from an image.
    ImageTagUpdate {
        image_id: u64,
        added: Vec<String>,
        removed: Vec<String>,
    },
    /// `image:batch_tag_update`: tags have been added to or removed from many images
    /// at once.
    ImageBatchTagUpdate {
        image_ids: Vec<u64>,
        added: Vec<String>,
        removed: Vec<String>,
    },
    /// `image:merge`: `image` has been merged into `duplicate_of` as a duplicate.
    /// `image` is now hidden and only has the fields of a deleted image.
    ImageMerge { image: Image, duplicate_of: Image },
    /// `post:create`: a forum post has been created.
    PostCreate {
        forum: Forum,
        topic: Topic,
        post: Post,
    },
}

impl Message {
    /// Parse the payload of the firehose event named `event`. Returns `None` for
    /// events this crate does not know about.
    fn parse(event: &str, payload: &Value) -> serde_json::Result<Option<Message>> {
        #[derive(Deserialize)]
        struct ImageId {
            image_id: u64,
        }

        #[derive(Deserialize)]
        struct Change<T> {
            image_id: u64,
            added: T,
            removed: T,
        }

        #[derive(Deserialize)]
        struct BatchChange {
            image_ids: Vec<u64>,
            added: Vec<String>,
            removed: Vec<String>,
        }

        #[derive(Deserialize)]
        struct Merge {
            image: Image,
            duplicate_of_image: Image,
        }

        #[derive(Deserialize)]
        struct ForumPost {
            forum: Forum,
            topic: Topic,
            post: Post,
        }

        fn de<'a, T: Deserialize<'a>>(payload: &'a Value) -> serde_json::Result<T> {
            T::deserialize(payload)
        }

        let msg = match event {
            "comment:create" => Message::CommentCreate(de::<CommentResponse>(payload)?.comment),
            "comment:update" => Message::CommentUpdate(de::<CommentResponse>(payload)?.comment),
            "image:create" => Message::ImageCreate(de::<ImageResponse>(payload)?.image),
            "image:update" => Message::ImageUpdate(de::<ImageResponse>(payload)?.image),
            "image:process" => Message::ImageProcess {
                image_id: de::<ImageId>(payload)?.image_id,
            },
            "image:description_update" => {
                let Change {
                    image_id,
                    added,
                    removed,
                } = de(payload)?;
                Message::ImageDescriptionUpdate {
                    image_id,
                    added,
                    removed,
                }
            }
            "image:source_update" => {
                let Change {
                    image_id,
                    added,
                    removed,
                } = de(payload)?;
                Message::ImageSourceUpdate {
                    image_id,
                    added,
                    removed,
                }
            }
            "image:tag_update" => {
                let Change {
                    image_id,
                    added,
                    removed,
                } = de(payload)?;
                Message::ImageTagUpdate {
                    image_id,
                    added,
                    removed,
                }
            }
            "image:batch_tag_update" => {
                let BatchChange {
                    image_ids,
                    added,
                    removed,
                } = de(payload)?;
                Message::ImageBatchTagUpdate {
                    image_ids,
                    added,
                    removed,
                }
            }
            "image:merge" => {
                let Merge {
                    image,
                    duplicate_of_image,
                } = de(payload)?;
                Message::ImageMerge {
                    image,
                    duplicate_of: duplicate_of_image,
                }
            }
            "post:create" => {
                let ForumPost { forum, topic, post } = de(payload)?;
                Message::PostCreate { forum, topic, post }
            }
            _ => return Ok(None),
        };
        Ok(Some(msg))
    }

    /// Call the hook of `callback` that responds to this event.
    async fn dispatch(self, callback: &(impl FirehoseAdaptor + Sync)) -> Result<()> {
        match self {
            Message::CommentCreate(cmt) => callback.comment_created(cmt).await,
            Message::CommentUpdate(cmt) => callback.comment_updated(cmt).await,
            Message::ImageCreate(img) => callback.image_created(img).await,
            Message::ImageUpdate(img) => callback.image_updated(img).await,
            Message::ImageProcess { image_id } => callback.image_processed(image_id).await,
            Message::ImageDescriptionUpdate {
                image_id,
                added,
                removed,
            } => {
                callback
                    .image_description_updated(image_id, added, removed)
                    .await
            }
            Message::ImageSourceUpdate {
                image_id,
                added,
                removed,
            } => {
                callback
                    .image_source_updated(image_id, added, removed)
                    .await
            }
            Message::ImageTagUpdate {
                image_id,
                added,
                removed,
            } => callback.image_tag_updated(image_id, added, removed).await,
            Message::ImageBatchTagUpdate {
                image_ids,
                added,
                removed,
            } => {
                callback
                    .image_batch_tag_updated(image_ids, added, removed)
                    .await
            }
            Message::ImageMerge {
                image,
                duplicate_of,
            } => callback.image_merged(image, duplicate_of).await,
            Message::PostCreate { forum, topic, post } => {
                callback.post_created(forum, topic, post).await
            }
        }
    }
}

/// Aborts a task when dropped, so the heartbeat stops along with the firehose.
struct AbortOnDrop(tokio::task::JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl Client {
    /// Subscribe to the site's firehose and call the hook of `callback` that responds
    /// to each event as it arrives.
    ///
    /// Returns `Ok(())` when the server closes the connection, and an error if the
    /// connection fails, the server refuses or closes the firehose channel, or a hook
    /// returns an error. Call it again to reconnect.
    ///
    /// Here is an example Adaptor implementation:
    ///
    /// ```rust
    /// use async_trait::async_trait;
    /// use philomena::*;
    /// struct Adaptor;
    ///
    /// #[async_trait]
    /// impl philomena::FirehoseAdaptor for Adaptor {
    ///   async fn image_created(&self, img: Image) -> Result<()> {
    ///     println!("new image: {} {:?}", img.id, img.view_url);
    ///     Ok(())
    ///   }
    ///
    ///   async fn comment_created(&self, cmt: Comment) -> Result<()> {
    ///     println!("new comment on image {}: {:?}", cmt.image_id, cmt.body);
    ///     Ok(())
    ///   }
    /// }
    /// ```
    pub async fn firehose(&self, callback: impl FirehoseAdaptor + Sync) -> Result<()> {
        let origin = url::Url::parse(&self.api_base)?
            .origin()
            .ascii_serialization();
        let mut url = self.url(&["socket", "websocket"])?;
        let scheme = match url.scheme() {
            "https" => "wss",
            "http" => "ws",
            other => anyhow::bail!("unsupported URL scheme {other}"),
        };
        url.set_scheme(scheme)
            .map_err(|()| anyhow::anyhow!("cannot change the scheme of {url} to {scheme}"))?;
        url.set_query(Some("vsn=2.0.0"));
        log::debug!("connecting to {url}");

        let mut req = url.as_str().into_client_request()?;
        let headers = req.headers_mut();
        headers.insert("Origin", HeaderValue::from_str(&origin)?);
        headers.insert("User-Agent", HeaderValue::from_str(&self.user_agent)?);

        let (ws_stream, _) = connect_async(req).await?;
        log::debug!("connected");

        let (mut sink, mut source) = ws_stream.split();
        sink.send(tungstenite::Message::text(JOIN_EVENT)).await?;
        log::debug!("sent join event {JOIN_EVENT}");

        let _heartbeat = AbortOnDrop(tokio::spawn(async move {
            let mut interval = tokio::time::interval(HEARTBEAT_INTERVAL);
            loop {
                interval.tick().await;
                log::debug!("sending heartbeat event {HEARTBEAT_EVENT}");
                if let Err(why) = sink.send(tungstenite::Message::text(HEARTBEAT_EVENT)).await {
                    log::error!("error sending heartbeat: {why:?}");
                    return;
                }
            }
        }));

        while let Some(msg) = source.next().await {
            let tungstenite::Message::Text(text) = msg? else {
                continue;
            };
            log::debug!("got message: {text}");

            let Ok((_join_ref, _ref, topic, event, payload)) =
                serde_json::from_str::<(Value, Value, String, String, Value)>(&text)
            else {
                log::debug!("ignoring malformed message: {text}");
                continue;
            };

            if topic != "firehose" {
                continue;
            }

            match event.as_str() {
                // The join is the only message sent on the firehose topic, so this is
                // its reply.
                "phx_reply" => {
                    if payload["status"] != "ok" {
                        anyhow::bail!("joining the firehose failed: {payload}");
                    }
                }
                "phx_error" | "phx_close" => {
                    anyhow::bail!("the firehose channel closed with {event}: {payload}")
                }
                _ => match Message::parse(&event, &payload) {
                    Ok(Some(msg)) => msg.dispatch(&callback).await?,
                    Ok(None) => log::info!("unknown event {event}: {payload}"),
                    Err(why) => log::error!("bad json: {event}: {why:?} {payload}"),
                },
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::{SinkExt, StreamExt};
    use serde_json::json;
    use std::sync::{Arc, Mutex};
    use tokio::net::TcpListener;
    use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};

    /// Records the hooks that were called.
    #[derive(Clone, Default)]
    struct Recorder(Arc<Mutex<Vec<String>>>);

    impl Recorder {
        fn push(&self, call: String) -> Result<()> {
            self.0.lock().unwrap().push(call);
            Ok(())
        }
    }

    #[async_trait]
    impl FirehoseAdaptor for Recorder {
        async fn image_created(&self, img: Image) -> Result<()> {
            self.push(format!("image_created {}", img.id))
        }

        async fn image_description_updated(
            &self,
            image_id: u64,
            added: String,
            removed: String,
        ) -> Result<()> {
            self.push(format!(
                "image_description_updated {image_id} {added:?} {removed:?}"
            ))
        }

        async fn image_processed(&self, id: u64) -> Result<()> {
            self.push(format!("image_processed {id}"))
        }

        async fn image_source_updated(
            &self,
            id: u64,
            added: Vec<String>,
            removed: Vec<String>,
        ) -> Result<()> {
            self.push(format!("image_source_updated {id} {added:?} {removed:?}"))
        }

        async fn image_tag_updated(
            &self,
            id: u64,
            added: Vec<String>,
            removed: Vec<String>,
        ) -> Result<()> {
            self.push(format!("image_tag_updated {id} {added:?} {removed:?}"))
        }

        async fn image_updated(&self, img: Image) -> Result<()> {
            self.push(format!("image_updated {}", img.id))
        }

        async fn comment_created(&self, cmt: Comment) -> Result<()> {
            self.push(format!("comment_created {}", cmt.id))
        }

        async fn comment_updated(&self, cmt: Comment) -> Result<()> {
            self.push(format!("comment_updated {}", cmt.id))
        }

        async fn post_created(&self, frm: Forum, top: Topic, pst: Post) -> Result<()> {
            self.push(format!(
                "post_created {} {} {}",
                frm.short_name, top.slug, pst.id
            ))
        }

        async fn image_batch_tag_updated(
            &self,
            ids: Vec<u64>,
            added: Vec<String>,
            removed: Vec<String>,
        ) -> Result<()> {
            self.push(format!(
                "image_batch_tag_updated {ids:?} {added:?} {removed:?}"
            ))
        }

        async fn image_merged(&self, img: Image, duplicate_of: Image) -> Result<()> {
            self.push(format!(
                "image_merged {} {} {:?}",
                img.id, duplicate_of.id, img.duplicate_of
            ))
        }
    }

    fn fixture(bytes: &[u8]) -> Value {
        serde_json::from_slice(bytes).unwrap()
    }

    /// Run a fake Phoenix server that answers the join with `join_status`, sends
    /// `events` on the firehose topic and closes the connection. Returns its base URL.
    async fn serve(join_status: &'static str, events: Vec<(&'static str, Value)>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let check = |req: &Request, resp: Response| {
                assert_eq!(req.uri().path(), "/socket/websocket");
                assert_eq!(req.uri().query(), Some("vsn=2.0.0"));
                assert_eq!(req.headers()["Origin"], format!("http://{addr}").as_str());
                assert!(
                    req.headers()["User-Agent"]
                        .to_str()
                        .unwrap()
                        .starts_with("test library/philomena/")
                );
                Ok(resp)
            };
            let mut ws = tokio_tungstenite::accept_hdr_async(stream, check)
                .await
                .unwrap();

            loop {
                let msg = ws.next().await.unwrap().unwrap();
                let msg: Value = serde_json::from_str(msg.to_text().unwrap()).unwrap();
                if msg[2] == "firehose" && msg[3] == "phx_join" {
                    break;
                }
            }

            let reply =
                json!(["0", "0", "firehose", "phx_reply", {"status": join_status, "response": {}}]);
            ws.send(tungstenite::Message::text(reply.to_string()))
                .await
                .unwrap();
            for (event, payload) in events {
                let msg = json!([null, null, "firehose", event, payload]);
                ws.send(tungstenite::Message::text(msg.to_string()))
                    .await
                    .unwrap();
            }
            ws.send(tungstenite::Message::text("not json"))
                .await
                .unwrap();
            ws.close(None).await.unwrap();
            while ws.next().await.is_some() {}
        });

        format!("http://{addr}/")
    }

    #[tokio::test]
    async fn firehose() {
        let _ = pretty_env_logger::try_init();

        let image = fixture(include_bytes!("../testdata/image_2336.json"));
        let comment = fixture(include_bytes!("../testdata/comment_1.json"));
        let deleted = json!({
            "id": 12,
            "created_at": "2020-04-24T23:10:58Z",
            "updated_at": "2020-04-24T23:10:58Z",
            "first_seen_at": "2020-04-24T23:10:58Z",
            "duplicate_of": 2366,
            "deletion_reason": null,
            "hidden_from_users": true,
        });
        let post = json!({
            "forum": fixture(include_bytes!("../testdata/forum_dis.json"))["forum"],
            "topic": fixture(include_bytes!("../testdata/forum_dis_topic_amamods.json"))["topic"],
            "post": fixture(include_bytes!("../testdata/post_1002.json"))["post"],
        });
        let tags = json!({"image_id": 2366, "added": ["orca"], "removed": ["dolphin"]});

        let base = serve(
            "ok",
            vec![
                ("comment:create", comment.clone()),
                ("comment:update", comment),
                ("image:create", image.clone()),
                ("image:update", image.clone()),
                ("image:process", json!({"image_id": 2366})),
                (
                    "image:description_update",
                    json!({"image_id": 2366, "added": "new", "removed": "old"}),
                ),
                ("image:source_update", tags.clone()),
                ("image:tag_update", tags),
                (
                    "image:batch_tag_update",
                    json!({"image_ids": [1, 2], "added": ["orca"], "removed": []}),
                ),
                (
                    "image:merge",
                    json!({"image": deleted, "duplicate_of_image": image["image"]}),
                ),
                ("post:create", post),
                ("image:unknown", json!({})),
                ("image:process", json!({"image_id": "not a number"})),
            ],
        )
        .await;

        let recorder = Recorder::default();
        let cli = Client::new(base.as_str(), "test", "").unwrap();
        cli.firehose(recorder.clone()).await.unwrap();

        assert_eq!(
            *recorder.0.lock().unwrap(),
            [
                "comment_created 1",
                "comment_updated 1",
                "image_created 2366",
                "image_updated 2366",
                "image_processed 2366",
                r#"image_description_updated 2366 "new" "old""#,
                r#"image_source_updated 2366 ["orca"] ["dolphin"]"#,
                r#"image_tag_updated 2366 ["orca"] ["dolphin"]"#,
                r#"image_batch_tag_updated [1, 2] ["orca"] []"#,
                "image_merged 12 2366 Some(2366)",
                "post_created dis ask-the-mods-anything 1002",
            ]
        );
    }

    #[tokio::test]
    async fn firehose_join_refused() {
        let _ = pretty_env_logger::try_init();

        let base = serve("error", vec![]).await;
        let cli = Client::new(base.as_str(), "test", "").unwrap();
        let err = cli.firehose(Recorder::default()).await.unwrap_err();
        assert!(err.to_string().contains("joining the firehose failed"));
    }
}
