pub fn pressure(force: f64, area: f64) -> f64 {
    force / area
}

pub fn hydrostatic_pressure(density: f64, gravity: f64, depth: f64) -> f64 {
    density * gravity * depth
}

pub fn buoyant_force(fluid_density: f64, displaced_volume: f64, gravity: f64) -> f64 {
    fluid_density * displaced_volume * gravity
}

pub fn continuity_equation(area1: f64, velocity1: f64, area2: f64) -> f64 {
    area1 * velocity1 / area2
}

pub fn bernoulli_pressure_difference(
    density: f64,
    velocity1: f64,
    velocity2: f64,
    height1: f64,
    height2: f64,
    gravity: f64,
) -> f64 {
    0.5 * density * (velocity1.powi(2) - velocity2.powi(2))
        + density * gravity * (height1 - height2)
}
