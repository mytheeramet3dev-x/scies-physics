use crate::constants::{GAS_CONSTANT, STEFAN_BOLTZMANN_CONSTANT};

pub fn heat_energy(mass: f64, specific_heat: f64, delta_temperature: f64) -> f64 {
    mass * specific_heat * delta_temperature
}

pub fn ideal_gas_pressure(moles: f64, temperature: f64, volume: f64) -> f64 {
    moles * GAS_CONSTANT * temperature / volume
}

pub fn ideal_gas_volume(moles: f64, temperature: f64, pressure: f64) -> f64 {
    moles * GAS_CONSTANT * temperature / pressure
}

pub fn first_law(delta_internal_energy: f64, heat_added: f64) -> f64 {
    heat_added - delta_internal_energy
}

pub fn thermal_efficiency(work_output: f64, heat_input: f64) -> f64 {
    work_output / heat_input
}

pub fn carnot_efficiency(hot_reservoir_kelvin: f64, cold_reservoir_kelvin: f64) -> f64 {
    1.0 - (cold_reservoir_kelvin / hot_reservoir_kelvin)
}

pub fn radiated_power(emissivity: f64, area: f64, temperature_kelvin: f64) -> f64 {
    emissivity * STEFAN_BOLTZMANN_CONSTANT * area * temperature_kelvin.powi(4)
}
