use gtk::prelude::*;
use relm4::factory::FactoryVecDeque;
use relm4::prelude::*;

use crate::components::pasta_row::PastaComponent;
use crate::config::{Config, Pasta};

pub struct App {
    pastas: FactoryVecDeque<PastaComponent>,
    config: Config,
}

#[derive(Debug)]
pub enum Msg {
    SaveToClipboard(String),
    CloseApp,
    PushPasta(Pasta),
}

#[relm4::component(pub)]
impl SimpleComponent for App {
    type Init = Config;
    type Input = Msg;
    type Output = ();

    view! {
        gtk::Window {
            set_title: Some("Copypasta"),
            set_default_size: (300, 200),

            add_controller = gtk::EventControllerKey {
                connect_key_pressed[sender] => move |_, key, _keycode, _state| {
                    if key == gtk::gdk::Key::Escape {
                        sender.input(Msg::CloseApp);
                        gtk::glib::Propagation::Proceed
                    } else {
                        gtk::glib::Propagation::Proceed
                    }
                }
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 5,
                set_margin_all: 5,

                #[local_ref]
                pastas_box -> gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 5,
                }
            }
        }
    }

    fn init(
        config: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let pastas = config.pastas.clone();
        let mut pastas_factory = FactoryVecDeque::builder()
            .launch(gtk::Box::default())
            .forward(sender.input_sender(), Msg::SaveToClipboard);

        {
            let mut guard = pastas_factory.guard();
            for pasta in pastas {
                guard.push_back(pasta);
            }
        }

        let model = App {
            pastas: pastas_factory,
            config,
        };
        let pastas_box = model.pastas.widget();
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, sender: ComponentSender<Self>) {
        match msg {
            Msg::SaveToClipboard(content) => {
                let Some(display) = gtk::gdk::Display::default() else {
                    eprintln!("Failed to find a default GDK display.");
                    return;
                };

                let clipboard = display.clipboard();
                let app_sender = sender.clone();

                gtk::glib::MainContext::default().spawn_local(async move {
                    if let Ok(Some(old_text)) = clipboard.read_text_future().await {
                        println!("Old clipboard content: '{}'", old_text);
                        app_sender.input(Msg::PushPasta(Pasta {
                            name: "archive".into(),
                            content: old_text.into(),
                        }))
                    }
                    clipboard.set_text(&content);
                    println!("Copied to clipboard: '{}'", content);
                    let _ = clipboard.store_future(gtk::glib::Priority::HIGH).await;
                    app_sender.input(Msg::CloseApp);
                });
            }
            Msg::CloseApp => {
                relm4::main_application().quit();
            }
            Msg::PushPasta(pasta) => {
                let mut guard = self.pastas.guard();
                guard.push_back(pasta.clone());
                self.config.push(pasta);
                self.config
                    .save_to_file()
                    .expect("Failed to sync config file.");
            }
        }
    }
}
