use eframe::egui::{CentralPanel, Panel, Slider, Ui};
use egui_plot::{HLine, Line, Plot, PlotPoints};
use snn::lif::LifNeuron;

use crate::{pulse::Pulse, simulation};

#[derive(PartialEq)]
enum Tab {
    Perceptron,
    Lif,
}

pub struct App {
    active_tab: Tab,
    lif: LifNeuron,
    pulse: Pulse,
}

impl App {
    pub fn new() -> Self {
        Self {
            active_tab: Tab::Perceptron,
            lif: LifNeuron {
                v_m: -70.0,
                v_rest: -70.0,
                r_m: 100.0,
                tau_m: 20.0,
                v_th: -60.0,
                v_reset: -70.0,
            },
            pulse: Pulse {
                amplitude: 0.2,
                duration: 5.0,
                period: 10.0,
            },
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
                Panel::right("controls").show(root, |ui| {
                    ui.add(
                        Slider::new(&mut self.lif.v_rest, -100.0..=-40.0)
                            .text("V_rest")
                            .suffix(" mV"),
                    );

                    ui.add(
                        Slider::new(&mut self.lif.r_m, 1.0..=500.0)
                            .text("R_m")
                            .suffix(" MOhm"),
                    );

                    ui.add(
                        Slider::new(&mut self.lif.tau_m, 1.0..=100.0)
                            .text("TAU_m")
                            .suffix(" ms"),
                    );

                    ui.add(
                        Slider::new(&mut self.lif.v_th, -80.0..=-20.0)
                            .text("V_th")
                            .suffix(" mV"),
                    );

                    ui.add(
                        Slider::new(&mut self.lif.v_reset, -100.0..=-40.0)
                            .text("V_reset")
                            .suffix(" mV"),
                    );

                    ui.separator();

                    ui.add(
                        Slider::new(&mut self.pulse.amplitude, 0.0..=1.0)
                            .text("Amplitude")
                            .suffix(" nA"),
                    );

                    ui.add(
                        Slider::new(&mut self.pulse.duration, 0.0..=self.pulse.period)
                            .text("Duration")
                            .suffix(" ms"),
                    );

                    ui.add(
                        Slider::new(&mut self.pulse.period, 1.0..=100.0)
                            .text("Period")
                            .suffix(" ms"),
                    );
                });

                CentralPanel::default().show(root, |ui| {
                    let samples = simulation::simulate(&mut self.lif, &self.pulse, 0.1, 200.0);

                    let points: PlotPoints<'_> = samples
                        .iter()
                        .map(|sample| [sample.t as f64, sample.v_m as f64])
                        .collect();

                    let line = Line::new("Membran potential", points);

                    Plot::new("membrane_plot").show(ui, |plot_ui| {
                        plot_ui.line(line);

                        plot_ui.hline(HLine::new("Threshold", self.lif.v_th));
                    });
                });
            }
        }
    }
}
