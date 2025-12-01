use iced::widget::{text, button, column, Column, Row, row};
use iced::{Element, window, Application, Task, Fill, Theme, executor, Settings};

struct blocker { 
    current_rules: Vec<rule_type>,
    page: u8,
}

enum rule_type {
    Target(String),
    Kind(String),
    Enabled(bool),
}

#[derive(Debug, Clone, Copy)] 
enum Message {
    rules_page,
    schedule_page,
    screentime_page,
    //remove_rule,
    //add_rule,
}





impl Application for blocker {
    type Message = Message;
    type Theme = Theme;
    type Executor = executor::Default;
    type Flags = ();
    fn update(&mut self, message: Message) {
        match message {
            Message::schedule_page => {
                self.page = 0;
            }
            Message::rules_page => {
                self.page = 1;
            }
            Message::screentime_page => {
                self.page = 2
            }
        }
    }
    fn view(&self) -> Column<Message> {
        let view_rules = button("Rules").on_press(Message::rules_page);
        let view_schedule = button("Schedule").on_press(Message::schedule_page);
        let view_screentime = button("Screentime").on_press(Message::screentime_page);
        let page_label = text(self.page);

        let interface = column![page_label, view_schedule, view_rules, view_screentime];

        interface
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}

pub fn main() -> iced::Result {
    blocker::run(Settings::default())
}

