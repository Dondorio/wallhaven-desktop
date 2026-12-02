use iced::{
    Element,
    Length::Fill,
    widget::{container, grid, image, scrollable, sensor, text},
};
use moka::sync::Cache;

#[derive(Debug, Clone)]
pub enum Message {
    ImagePoppedIn(String),
    SearchResult(Vec<String>),
}

// propagate message to parent update function
pub enum Event {
    DownloadImage(String),
}

pub struct State {
    images: Cache<String, Option<image::Handle>>,
    image_list: Vec<String>,
    pub searching: bool,
}

impl State {
    pub fn new(cache: Cache<String, Option<image::Handle>>) -> Self {
        Self {
            image_list: Vec::new(),
            searching: false,
            images: cache,
        }
    }

    pub fn update(&mut self, message: Message) -> Option<Event> {
        match message {
            Message::ImagePoppedIn(url) => {
                if self.images.contains_key(&url) {
                    return None;
                }
                return Some(Event::DownloadImage(url));
            }
            Message::SearchResult(items) => {
                self.image_list = items;
                self.searching = false;
            }
        }

        None
        // (Task::none(), None)
    }

    pub fn view(&self) -> iced::Element<'_, Message> {
        let gallery = scrollable(
            grid(self.image_list.iter().map(|url| {
                let content = match self.images.get(url) {
                    Some(Some(handle)) => Element::from(image(handle).width(Fill).height(Fill)),
                    Some(None) => text("downloading...").into(),
                    None => text("loading").into(),
                };

                sensor(container(content).style(container::dark).center(Fill))
                    .on_show(|_| Message::ImagePoppedIn(url.clone()))
                    .into()
            }))
            .spacing(8)
            .fluid(300),
        )
        .width(Fill);

        match self.searching {
            false => iced::Element::from(gallery),
            true => container(text("Searching...").size(32).center())
                .center(Fill)
                .into(),
        }
    }
}
