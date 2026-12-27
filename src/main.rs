use iced::{Element, Task, widget::{button, column, row, text}};

//fn load_json() -> 

#[derive(Clone, Debug)]
enum Message {
    AddTask,
    RemoveTask,
    EditTask
}

struct UsersTask {
    id: usize,
    name: String,
    desc: String,
}

#[derive(Default)]
struct App {
    tasks: Vec<UsersTask>,
    path: String
}

impl App {
    fn new() -> Self {
        let mut tasks = Vec::new();

        tasks.push(
            UsersTask {
                id: 0,
                name: "Main Task".to_string(),
                desc: "It's my first task".to_string(),
            }
        ); 

        Self {
            tasks: tasks,
            path: String::new(),
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::EditTask => println!("Edit!"),
            _ => {}
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Message>{
        let tasks = iced::widget::Column::with_children(
            self.tasks.iter().enumerate().map(|(i, task)| {
                row![
                    text(format!("{}, {}", i, &task.name)).size(20),
                    text(&task.desc).size(20),
                    button("edit").on_press(Message::EditTask),
                ]
                .spacing(10)
                .into()
            })
        );

        column![
            tasks
        ]
        .into()
    }
}

fn main() -> Result<(), iced::Error> {
    iced::application(App::new, App::update, App::view).run()
}
