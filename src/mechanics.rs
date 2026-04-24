use crate::constants::GRAVITATIONAL_CONSTANT;

pub fn force(mass: f64, acceleration: f64) -> f64 {
    mass * acceleration
}

pub fn momentum(mass: f64, velocity: f64) -> f64 {
    mass * velocity
}

pub fn impulse(force: f64, delta_time: f64) -> f64 {
    force * delta_time
}

pub fn kinetic_energy(mass: f64, velocity: f64) -> f64 {
    0.5 * mass * velocity.powi(2)
}

pub fn gravitational_potential_energy(mass: f64, gravity: f64, height: f64) -> f64 {
    mass * gravity * height
}

pub fn universal_gravitation(m1: f64, m2: f64, distance: f64) -> f64 {
    GRAVITATIONAL_CONSTANT * m1 * m2 / distance.powi(2)
}

pub fn final_velocity(u: f64, a: f64, t: f64) -> f64 {
    u + a * t
}

pub fn displacement(u: f64, a: f64, t: f64) -> f64 {
    u * t + 0.5 * a * t.powi(2)
}

pub fn velocity_from_displacement(u: f64, a: f64, s: f64) -> f64 {
    (u.powi(2) + 2.0 * a * s).sqrt()
}

pub fn angular_velocity(angle_radians: f64, time: f64) -> f64 {
    angle_radians / time
}

pub fn centripetal_force(mass: f64, velocity: f64, radius: f64) -> f64 {
    mass * velocity.powi(2) / radius
}
