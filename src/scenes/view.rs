use iced::widget::{column, image};
use moka::sync::Cache;

use crate::download;

#[derive(Debug, Clone)]
pub enum Message {}

pub enum Event {
    DownloadImage(String),
}

pub struct State {
    cache: Cache<String, Option<image::Handle>>,
    image: download::Image,
}

impl State {
    pub fn new(cache: Cache<String, Option<image::Handle>>, image: download::Image) -> Self {
        Self { cache, image }
    }

    pub fn update(&mut self, message: Message) -> Option<Event> {
        None
    }

    pub fn view(&self) -> iced::Element<'_, Message> {
        column!["todo"].into()
    }
}
