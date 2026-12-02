use iced::widget::image::Handle;
use serde::{Deserialize, Serialize};
use serde_this_or_that::as_f64;
use sipper::StreamExt;
use sipper::{Straw, sipper};

use std::sync::{Arc, LazyLock};

static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(reqwest::Client::new);

pub type Result = core::result::Result<(String, Handle), Error>;

#[derive(Debug, Clone)]
pub enum Error {
    RequestFailed(Arc<reqwest::Error>),
    NoContentLength,
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Error::RequestFailed(Arc::new(error))
    }
}

pub type Url = String;

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResponse {
    data: Vec<Image>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Image {
    id: String,
    url: Url,
    resolution: String,
    #[serde(deserialize_with = "as_f64")]
    ratio: f64,
    file_type: String,
    path: Url,
    thumbs: Thumbs,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Thumbs {
    large: Url,
    original: Url,
    small: Url,
}

//  Wallpaper info can be accessed via URL
// https://wallhaven.cc/api/v1/w/<ID here>

// NSFW wallpapers are blocked to guests. Users can access them by providing their API key:
// https://wallhaven.cc/api/v1/w/<ID>?apikey=<API KEY>

pub async fn search(query: String) -> Vec<String> {
    let q = "https://wallhaven.cc/api/v1/search?q=".to_string() + &query.replace(" ", "+");

    let response = CLIENT.get(q).send().await.expect("client get: ");

    let j = response
        .json::<SearchResponse>()
        .await
        .expect("parse search response: ");

    println!("{:#?}", j);

    j.data
        .iter()
        .map(|e| format!("https://th.wallhaven.cc/orig/{}/{}.jpg", &e.id[0..2], e.id))
        .collect()
}

pub fn download(url: Url) -> impl Straw<(String, Handle), f32, Error> {
    sipper(async move |mut progress| {
        let response = CLIENT.get(&url).send().await?;
        let total = response.content_length().ok_or(Error::NoContentLength)?;

        let _ = progress.send(0.0).await;

        let mut byte_stream = response.bytes_stream();
        let mut downloaded = 0;

        let mut result = vec![];

        while let Some(next_bytes) = byte_stream.next().await {
            let bytes = next_bytes?;
            result.extend_from_slice(&bytes);

            downloaded += bytes.len();
            let _ = progress
                .send(100.0 * downloaded as f32 / total as f32)
                .await;
        }

        let handle = Handle::from_bytes(result);

        Ok((url, handle))
    })
}
