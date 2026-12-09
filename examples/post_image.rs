use philomena::{Client, ImageMeta, Result};

#[tokio::main]
async fn main() -> Result<()> {
    pretty_env_logger::init();
    let api_token: &str = &std::env::var("API_TOKEN")?;
    let cli = Client::new("http://127.0.0.1:8080/", "Testificate", api_token)?;

    let img = cli
        .post_image(
            "https://christine.website/static/img/tarot_death.jpg",
            ImageMeta {
                description: Some("this is a test upload".into()),
                tag_input:
                    "oc:cadey (cadey), artist:cadey, vector, haskell, orcadragon, orca, dragon, safe"
                        .into(),
                source_url: Some("https://christine.website/static/img/".into()),
                ..ImageMeta::default()
            },
        )
        .await?;

    println!("{:?}", img);

    Ok(())
}
