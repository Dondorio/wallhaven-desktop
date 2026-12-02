mod download;
mod scenes;

use iced::Length::Fill;
use iced::widget::{
    self, button, column, container, image, mouse_area, opaque, row, space, stack, text, text_input,
};
use iced::{Task, Theme};
use moka::sync::Cache;

struct App {
    searchbox_text: String,
    search_query: String,
    images: Cache<String, Option<image::Handle>>,
    scene: scenes::Scene,
    searching: bool,
    show_hamburger: bool,
    image_list: Vec<String>,
}

#[derive(Debug, Clone)]
enum Message {
    SearchBoxChanged(String),
    Search(String),
    SearchResult(Vec<String>),
    Download(String),
    DownloadFinished(download::Result),
    DownloadUpdate(f32),
    ToggleHamburger,
    Scene(scenes::Message),
}

impl App {
    fn new() -> Self {
        let cache = Cache::new(1_000);

        Self {
            searchbox_text: "".into(),
            search_query: "".into(),
            scene: scenes::Scene::Search(scenes::search::State::new(cache.clone())),
            images: cache,
            searching: false,
            show_hamburger: false,
            image_list: Vec::new(),
        }
    }

    fn update(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::SearchBoxChanged(s) => self.searchbox_text = s,
            Message::Search(s) => {
                if let scenes::Scene::Search(s) = &mut self.scene {
                    s.searching = true;
                }

                self.search_query = s;

                return Task::perform(download::search(self.search_query.clone()), |r| {
                    Message::Scene(scenes::Message::Search(
                        scenes::search::Message::SearchResult(r),
                    ))
                });
            }
            Message::SearchResult(a) => {
                self.image_list = a;
                self.searching = false;
            }
            Message::Download(url) => {
                self.images.insert(url.clone(), None);

                return iced::Task::sip(
                    download::download(url),
                    Message::DownloadUpdate,
                    Message::DownloadFinished,
                );
            }
            Message::DownloadFinished(h) => match h {
                Ok((url, h)) => {
                    self.images.insert(url.into(), Some(h));
                }
                Err(_) => panic!("download finished error"),
            },
            Message::DownloadUpdate(_) => {}
            Message::ToggleHamburger => self.show_hamburger = !self.show_hamburger,

            // Search scene
            Message::Scene(scenes::Message::Search(m))
                if let scenes::Scene::Search(s) = &mut self.scene =>
            {
                if let Some(e) = s.update(m) {
                    match e {
                        scenes::search::Event::DownloadImage(url) => {
                            return Task::done(Message::Download(url));
                        }
                    };
                };
            }
            Message::Scene(_message) => todo!(),
        }
        iced::Task::none()
    }

    fn view(&self) -> iced::Element<'_, Message> {
        let header = container(
            widget::row!(
                text_input("Search query", &self.searchbox_text)
                    .on_input(|i| { Message::SearchBoxChanged(i) })
                    .on_submit(Message::Search(self.searchbox_text.clone())),
                button("󰍉").on_press(Message::Search(self.searchbox_text.clone())),
                button("󰍜").on_press(Message::ToggleHamburger)
            )
            .spacing(8),
        )
        .style(container::dark)
        .padding(8)
        .center_y(64)
        .center_x(Fill);

        let scene = self.scene.view().map(Message::Scene);

        let content = container(column![header, scene].height(Fill).spacing(8))
            .center(Fill)
            .width(Fill)
            .height(Fill)
            .into();

        if !self.show_hamburger {
            return content;
        }

        let close_area =
            opaque(mouse_area(space().width(Fill).height(Fill)).on_press(Message::ToggleHamburger));

        let hamburger = container(opaque(
            container(
                column![
                    button("Home")
                        .width(Fill)
                        .on_press(Message::ToggleHamburger),
                    button("Settings")
                        .width(Fill)
                        .on_press(Message::ToggleHamburger),
                    row![
                        button("+").width(24).height(24),
                        text("100%").width(Fill).height(24).center(),
                        button("-").width(24).height(24)
                    ]
                ]
                .spacing(8),
            )
            .width(200)
            .padding(12)
            .style(container::rounded_box),
        ))
        .align_right(Fill)
        .align_top(Fill)
        .padding(16);

        stack!(content, close_area, hamburger).into()
    }
}

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("Wallhaven desktop")
        .theme(Theme::Moonfly)
        .run()
}
