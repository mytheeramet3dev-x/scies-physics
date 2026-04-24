use crate::constants::SPEED_OF_LIGHT;

pub fn wave_speed(frequency: f64, wavelength: f64) -> f64 {
    frequency * wavelength
}

pub fn frequency(speed: f64, wavelength: f64) -> f64 {
    speed / wavelength
}

pub fn wavelength(speed: f64, frequency: f64) -> f64 {
    speed / frequency
}

pub fn period(frequency: f64) -> f64 {
    1.0 / frequency
}

pub fn intensity(power: f64, area: f64) -> f64 {
    power / area
}

pub fn photon_frequency_from_wavelength(wavelength: f64) -> f64 {
    SPEED_OF_LIGHT / wavelength
}
