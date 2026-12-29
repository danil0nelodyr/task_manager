use std::fs;

use iced::{Element, Length, Task, Theme, widget::{button, container, row, text}};
use serde::{Deserialize, Serialize};

fn tasks_list(app: &App) -> iced::widget::Column<'_, Message>
{
    iced::widget::Column::with_children(
        app.tasks.iter().enumerate().map(|(i, task)| {
            container(
                row![
                    text(format!("Task {}. {}", i, &task.name))
                    .size(16)
                    .width(Length::Fill),

                    button("View")
                    .on_press(Message::ViewTask(i))
                    .width(Length::Shrink),

                    button("Edit")
                    .on_press(Message::EditTask(i))
                    .width(Length::Shrink),

                    button("Delete")
                    .on_press(Message::RemoveTask(i))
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
}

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
    ViewTask(usize),
    AddTask,
    RemoveTask(usize),
    EditTask(usize)
}

#[derive(Serialize, Deserialize, Debug)]
struct UsersTask {
    id: usize,
    name: String,
    desc: String,
}

#[derive(Default)]
struct App {
    count: usize,
    tasks: Vec<UsersTask>,
}

impl App {
    fn new() -> Self {
        let tasks = load_json("./users_task.json").unwrap_or_default();
        let count = tasks.len();
        Self {
            count,
            tasks,
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::EditTask(_) => save_json("./users_task.json", &self.tasks).unwrap(),
            Message::AddTask => {
                self.tasks.push(
                    UsersTask { id: (self.count + 1), name: String::from("New"), desc: String::new() }
                );
            },
            Message::RemoveTask(i) => {self.tasks.remove(i);},
            _ => {}
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Message>{
        let tasks: iced::widget::Column<'_, Message> = tasks_list(self)
        .width(Length::Fill)
        .spacing(5);

        iced::widget::column![
            container(text("Task Manager").size(32)).style(container::rounded_box),
            tasks,
            button("+").on_press(Message::AddTask).width(Length::Shrink)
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
