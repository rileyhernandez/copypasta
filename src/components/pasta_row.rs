use crate::config::Pasta;
use gtk::prelude::*;
use relm4::prelude::*;

pub struct PastaComponent {
    name: String,
    content: String,
}

#[derive(Debug)]
pub enum PastaMsg {
    ButtonClicked,
}

#[relm4::factory(pub)]
impl FactoryComponent for PastaComponent {
    type Init = Pasta;
    type Input = PastaMsg;
    type Output = String;
    type CommandOutput = ();
    type ParentWidget = gtk::Box;

    fn init_model(init: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        Self {
            name: init.name,
            content: init.content,
        }
    }

    view! {
        gtk::Button {
            set_label: &self.name,
            connect_clicked => PastaMsg::ButtonClicked,
        }
    }

    fn update(&mut self, msg: Self::Input, sender: FactorySender<Self>) {
        match msg {
            PastaMsg::ButtonClicked => {
                let _ = sender.output(self.content.clone());
            }
        }
    }
}
