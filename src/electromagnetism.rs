use crate::constants::{COULOMB_CONSTANT, VACUUM_PERMITTIVITY};
use scies_math::linear_algebra::Vector3;

pub fn coulomb_force(q1: f64, q2: f64, distance: f64) -> f64 {
    COULOMB_CONSTANT * q1 * q2 / distance.powi(2)
}

pub fn electric_field(force: f64, charge: f64) -> f64 {
    force / charge
}

pub fn electric_potential_energy(charge: f64, potential: f64) -> f64 {
    charge * potential
}

pub fn capacitance(charge: f64, potential_difference: f64) -> f64 {
    charge / potential_difference
}

pub fn parallel_plate_capacitance(area: f64, separation: f64) -> f64 {
    VACUUM_PERMITTIVITY * area / separation
}

pub fn ohms_law_current(voltage: f64, resistance: f64) -> f64 {
    voltage / resistance
}

pub fn electric_power(voltage: f64, current: f64) -> f64 {
    voltage * current
}

pub fn magnetic_force(charge: f64, velocity: Vector3, magnetic_field: Vector3) -> Vector3 {
    velocity.cross(magnetic_field) * charge
}
