use std::fs;

use iced::{Element, Length, Task, Theme, overlay::menu::State, widget::{button, column, container, row, text}};
use serde::{Deserialize, Serialize};

fn theme(state: &App) -> Theme {
    Theme::TokyoNight
}

fn load_json(path: &str) -> anyhow::Result<Vec<UsersTask>> {
    let content = fs::read_to_string(path)?;
    let tasks: Vec<UsersTask> = serde_json::from_str(&content)?;

    Ok(tasks)
}

fn save_json(path: &str, tasks: &[UsersTask]) -> anyhow::Result<()> {
    let json = serde_json::to_string_pretty(tasks)?;
    fs::write(path, json)?;
    Ok(())
}

#[derive(Clone, Debug)]
enum Message {
    ViewTask,
    AddTask,
    RemoveTask,
    EditTask
}

#[derive(Serialize, Deserialize, Debug)]
struct UsersTask {
    id: usize,
    name: String,
    desc: String,
}

#[derive(Default)]
struct App {
    tasks: Vec<UsersTask>,
}

impl App {
    fn new() -> Self {
        let tasks = load_json("./users_task.json").unwrap_or_default();

        Self {
            tasks: tasks,
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::EditTask => save_json("./users_task.json", &self.tasks).unwrap(),
            _ => {}
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Message>{
        let tasks: iced::widget::Column<'_, Message> = iced::widget::Column::with_children(
            self.tasks.iter().enumerate().map(|(i, task)| {
                container(
                    row![
                        text(format!("Task {}. {}", i, &task.name))
                        .size(16)
                        .width(Length::Fill),

                        button("View")
                        .on_press(Message::ViewTask)
                        .width(Length::Shrink),

                        button("Edit")
                        .on_press(Message::EditTask)
                        .width(Length::Shrink),

                        button("Delete")
                        .on_press(Message::RemoveTask)
                        .width(Length::Shrink)
                    ]
                    .spacing(15)
                    .padding(10)
                )
                .style(|_theme: &Theme| container::Style {
                    background: Some(iced::Background::Color(iced::Color::from_rgb(0.1, 0.1, 0.2))),
                    ..container::Style::default()
                })
                .into()
            })
        )
        .width(Length::Fill)
        .spacing(5);

        column![
            container(text("Task Manager").size(32)).style(container::rounded_box),
            tasks
        ]
        .spacing(10)
        .into()
    }
}

fn main() -> Result<(), iced::Error> {
    iced::application(App::new, App::update, App::view)
    .theme(theme)
    .run()
}
