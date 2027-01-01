use eframe::egui::{CentralPanel, Panel, Ui};

#[derive(PartialEq)]
enum Tab {
    Perceptron,
    Lif,
}

pub struct App {
    active_tab: Tab,
}

impl App {
    pub fn new() -> Self {
        Self {
            active_tab: Tab::Perceptron,
        }
    }

    pub fn show(&mut self, root: &mut Ui) {
        Panel::top("tab").show(root, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.active_tab, Tab::Perceptron, "Perceptron");
                ui.selectable_value(&mut self.active_tab, Tab::Lif, "LIF Neuron");
            });
        });

        match self.active_tab {
            Tab::Perceptron => {
                CentralPanel::default().show(root, |ui| {
                    ui.heading("Visualization Perceptron");
                });
            }

            Tab::Lif => {
                CentralPanel::default().show(root, |ui| {
                    ui.heading("Visualization Lif");
                });
            }
        }
    }
}
