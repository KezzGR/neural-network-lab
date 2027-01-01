use snn::lif::LifNeuron;

use crate::pulse::Pulse;

#[derive(Debug)]
pub struct Sample {
    pub t: f32,
    pub v_m: f32,
    pub i_ext: f32,
    pub spike: bool,
}

pub fn simulate(neuron: &mut LifNeuron, pulse: &Pulse, dt: f32, duration: f32) -> Vec<Sample> {
    let mut samples = Vec::new();

    neuron.v_m = neuron.v_rest;
    let mut t = 0.0;
    let mut i_ext = pulse.current_at(t);

    let steps = (duration / dt).round() as usize;

    samples.push(Sample {
        t,
        v_m: neuron.v_m,
        i_ext,
        spike: false,
    });

    for i in 1..=steps {
        let spike = neuron.step(i_ext, dt);

        t = i as f32 * dt;

        i_ext = pulse.current_at(t);

        samples.push(Sample {
            t,
            v_m: neuron.v_m,
            i_ext,
            spike,
        });
    }

    samples
}
