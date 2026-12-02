pub mod search;
pub mod view;

pub enum Scene {
    Search(search::State),
    View(view::State),
    Settings,
}

#[derive(Debug, Clone)]
pub enum Message {
    Search(search::Message),
    View(view::Message),
}

impl Scene {
    pub fn view(&self) -> iced::Element<'_, Message> {
        match self {
            Scene::Search(s) => s.view().map(Message::Search),
            Scene::View(s) => s.view().map(Message::View),
            Scene::Settings => todo!(),
        }
    }
}
