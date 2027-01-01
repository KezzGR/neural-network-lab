use snn::lif::LifNeuron;

use crate::{app::App, pulse::Pulse, simulation::Sample};

mod app;
mod neuron;
mod pulse;
mod simulation;

fn main() -> eframe::Result {
    let mut app = App::new();

    eframe::run_ui_native(
        "Neural Network Lab",
        eframe::NativeOptions::default(),
        move |root, _frame| {
            app.show(root);
        },
    )
}
