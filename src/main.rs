use std::fs;

use iced::{Element, Length, Task, Theme, widget::{button, container, row, text, text_input, text_editor}};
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
    EditTask(usize),
    EditName(String),
    EditDesc(text_editor::Action),
    RemoveEdit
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
    edit_name: String,
    edit_desc: text_editor::Content,
    selected_edit: Option<usize>
}

impl App {
    fn new() -> Self {
        let tasks = load_json("./users_task.json").unwrap_or_default();
        let count = tasks.len();
        Self {
            count,
            tasks,
            edit_name: String::new(),
            edit_desc: text_editor::Content::new(),
            selected_edit: None,
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::EditTask(i) => self.selected_edit = Some(i),
            Message::AddTask => {
                self.tasks.push(
                    UsersTask { id: (self.count + 1), name: String::from("New"), desc: String::new() }
                );
            },
            Message::RemoveTask(i) => {self.tasks.remove(i);},
            Message::RemoveEdit => self.selected_edit = None,
            Message::EditDesc(desc) => self.edit_desc.perform(desc),
            Message::EditName(name) => self.edit_name = name,
            _ => {}
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Message>{
        if let Some(i) = self.selected_edit {
            return iced::widget::column![
                button("X").on_press(Message::RemoveEdit),
                text_input("Name", &self.edit_name).on_input(Message::EditName),
                text_editor(&self.edit_desc)
                  .on_action(Message::EditDesc)
                  .height(Length::Fixed(512.0))
            ].into();
        } else {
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
}

fn main() -> Result<(), iced::Error> {
    iced::application(App::new, App::update, App::view)
    .theme(theme)
    .run()
}
