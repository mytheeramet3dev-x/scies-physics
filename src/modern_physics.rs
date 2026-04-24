use crate::constants::{PLANCK_CONSTANT, SPEED_OF_LIGHT};

pub fn photon_energy(frequency: f64) -> f64 {
    PLANCK_CONSTANT * frequency
}

pub fn photon_energy_from_wavelength(wavelength: f64) -> f64 {
    PLANCK_CONSTANT * SPEED_OF_LIGHT / wavelength
}

pub fn de_broglie_wavelength(momentum: f64) -> f64 {
    PLANCK_CONSTANT / momentum
}

pub fn mass_energy_equivalence(mass: f64) -> f64 {
    mass * SPEED_OF_LIGHT.powi(2)
}

pub fn time_dilation(proper_time: f64, velocity: f64) -> f64 {
    proper_time / (1.0 - (velocity.powi(2) / SPEED_OF_LIGHT.powi(2))).sqrt()
}

pub fn length_contraction(proper_length: f64, velocity: f64) -> f64 {
    proper_length * (1.0 - (velocity.powi(2) / SPEED_OF_LIGHT.powi(2))).sqrt()
}

pub fn radioactive_decay(initial_amount: f64, decay_constant: f64, time: f64) -> f64 {
    initial_amount * (-decay_constant * time).exp()
}
