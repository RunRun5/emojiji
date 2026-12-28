use unicode_segmentation::UnicodeSegmentation;
use std::fs;
use iced::{Task, Element, Length, /*Length::Fill, Padding,*/ widget::{/*Column, Row, Text, TextInput, button,*/ text, column, row, scrollable, text_editor}, Subscription, event};
use iced::widget::{Row, button, container, space};
use iced::keyboard::{Key, key};

#[derive(Debug, Clone)]
enum Message {
    Copy(String),
    Tab(usize),
    Exit
}

struct App {
    groups: Vec<Vec<String>>,
    group: usize
}
impl App {
    fn new(groups: Vec<Vec<String>>) -> Self {
        Self { groups, group: 0 }
    }
    fn view(&self) -> Element<'_, Message> {

        let emoji_roww: Row<'_, Message> = self.groups[self.group].iter().map(|ch| {
            button(text!("{}", ch).center().size(20)).on_press(Message::Copy(ch.clone())).width(40).height(40).into()
        }).collect();

        let tabs_row: Row<'_, Message> = self.groups.iter().enumerate().map(|(n, symbols)| {
            let btn = button(
                text!("{}: {}{}", n, symbols.iter().take(4).cloned().collect::<String>(), if symbols.len() > 4 {"…"} else {""})
                .center().style(text::warning))
            .style(button::text)
            .on_press(Message::Tab(n));
            container(btn).style(
                if n == self.group {container::success} else {container::rounded_box}
            ).into()
        }).collect();

        column![
            scrollable(emoji_roww.padding(5).spacing(3).wrap()).height(Length::Fill),
            space().height(Length::Shrink),
            column![text("Groups:").center(), tabs_row.spacing(2).wrap()].width(Length::Fill).height(Length::Shrink),
        ].into()
    }
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Copy(ch) => {
                return iced::clipboard::write(ch.to_string()).chain(iced::exit())
            },
            Message::Tab(group) => {self.group = group},
            Message::Exit => {return iced::exit()},
            // _ => {}
        }

        Task::none()
    }
    fn subscr(&self) -> Subscription<Message> {
        event::listen().filter_map(|e| {
            match e {
                iced::Event::Keyboard(kb) => {
                    match kb {
                        iced::keyboard::Event::KeyPressed { key, ..} => {
                            if Key::Named(key::Named::Escape) == key {
                                Some(Message::Exit)
                            } else {
                                None
                            }
                        },
                        _ => None
                    }
                },
                _ => None
            }
        })
    }
}

fn main() {
    let emojis_str: String = match fs::read_to_string(".config/emojis") {
        Ok(x) => x.to_string(),
        Err(e) => {println!("Cannot read `.config/emojis`: {e}"); String::new()},
    };

    let groups: Vec<Vec<String>> = emojis_str.split("\n").filter_map(|group_str| {
        if group_str.is_empty() {
            return None
        }
        let chars: Vec<String> = UnicodeSegmentation::graphemes(group_str, true).map(|g| g.to_string()).collect();
        Some(chars)
        // group_str.to_string()
    }).collect();

    iced::application(move || App::new(groups.clone()), App::update, App::view).title("Emojiji")
    .subscription(App::subscr)
    .window_size(
        iced::Size::new(400f32, 300f32)
    )
    .resizable(false) //why didnt that working

    // .font(include_bytes!("../assets/NotoColorEmoji-Regular.ttf"))

    .run()
    .unwrap();
}