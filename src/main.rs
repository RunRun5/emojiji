use iced::Font;
use unicode_segmentation::UnicodeSegmentation;
use std::{fs, vec};
use std::thread;
use std::time::Duration;
use iced::{Task, Element, Length, /*Length::Fill, Padding,*/ widget::{/*Column, Row, Text, TextInput, button,*/ text, column, row, scrollable, text_editor}};
use iced::widget::{Row, button, container, progress_bar, space, text_input};

#[derive(Debug, Clone)]
enum Message {
    Copy(char),
    Tab(usize)
}

struct App {
    groups: Vec<String>,
    group: usize
}
impl App {
    fn new(groups: Vec<String>) -> Self {
        Self { groups, group: 0 }
    }
    fn view(&self) -> Element<'_, Message> {

        let emoji_roww: Row<'_, Message> = self.groups[self.group].chars().map(|c| {
            button(text!("{}", c).center()).on_press(Message::Copy(c)).width(40).height(40).into()
        }).collect();

        let tabs_row: Row<'_, Message> = self.groups.iter().enumerate().map(|(n, name)| {
            let btn = button(
                if name.len() > 4 {
                    text!("{}: {}…", n, name.chars().take(4).collect::<String>())
                } else {
                    text!("{}: {}", n, name)
                }
                .center().style(text::warning))
            .style(button::text)
            .on_press(Message::Tab(n));
            container(btn).style(
                if n == self.group {container::success} else {container::rounded_box}
            ).into()
        }).collect();

        column![
            emoji_roww.padding(5).spacing(3).wrap(),
            space().height(Length::Fill),
            column![text("Groups:").center(), tabs_row.spacing(2).wrap()].width(Length::Fill),
        ].into()
    }
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Copy(ch) => {
                return iced::clipboard::write(ch.to_string()).chain(iced::exit())
            },
            Message::Tab(group) => {self.group = group},
        }

        Task::none()
    }
}

fn main() {
    let emojis_str: String = match fs::read_to_string(".config/emojis") {
        Ok(x) => x.to_string(),
        Err(e) => {println!("Cannot read `config/emojis`: {e}"); String::new()},
    };

    let groups: Vec<String> = emojis_str.split("\n").map(|e| e.to_string()).collect();

    iced::application(move || App::new(groups.clone()), App::update, App::view).title("Emojiji")
    .window_size(
        iced::Size::new(400f32, 300f32)
    )
    .resizable(false)
    // .font(include_bytes!("../assets/NotoColorEmoji-Regular.ttf"))
    .run()
    .unwrap();
}