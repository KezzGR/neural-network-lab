use eframe::egui::{CentralPanel, Id, Panel, Slider, Ui};
use egui_plot::{HLine, Line, Plot, PlotPoints, VLine};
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
                    let height = ui.available_height();

                    let samples = simulation::simulate(&mut self.lif, &self.pulse, 0.1, 200.0);

                    let membrane_potential_points: PlotPoints<'_> = samples
                        .iter()
                        .map(|sample| [sample.t as f64, sample.v_m as f64])
                        .collect();

                    let input_current_points: PlotPoints<'_> = samples
                        .iter()
                        .map(|sample| [sample.t as f64, sample.i_ext as f64])
                        .collect();

                    let membrane_potential_line =
                        Line::new("Membrane potential", membrane_potential_points);
                    let input_current_line = Line::new("Input current", input_current_points);

                    let time_axis = Id::unique("time_axis");

                    Plot::new("membrane_potential_plot")
                        .height(height / 2.0)
                        .link_axis(time_axis, [true, false])
                        .y_axis_min_width(50.0)
                        .include_x(0.0)
                        .include_x(200.0)
                        .show(ui, |plot_ui| {
                            plot_ui.line(membrane_potential_line);

                            plot_ui.hline(HLine::new("Threshold", self.lif.v_th));
                        });

                    Plot::new("input_current_plot")
                        .height(height / 4.0)
                        .link_axis(time_axis, [true, false])
                        .y_axis_min_width(50.0)
                        .include_x(0.0)
                        .include_x(200.0)
                        .include_y(0.0)
                        .include_y(self.pulse.amplitude.max(0.01))
                        .show(ui, |plot_ui| {
                            plot_ui.line(input_current_line);
                        });

                    Plot::new("spikes_plot")
                        .link_axis(time_axis, [true, false])
                        .y_axis_min_width(50.0)
                        .include_x(0.0)
                        .include_x(200.0)
                        .show(ui, |plot_ui| {
                            for sample in samples.iter().filter(|sample| sample.spike) {
                                plot_ui.vline(VLine::new("Spike", sample.t));
                            }
                        });
                });
            }
        }
    }
}
