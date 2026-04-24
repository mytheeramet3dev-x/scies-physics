use crate::errors::{SciError, SciResult};

pub fn celsius_to_kelvin(celsius: f64) -> SciResult<f64> {
    let kelvin = celsius + 273.15;
    if kelvin < 0.0 {
        return Err(SciError::DomainError("temperature below absolute zero"));
    }
    Ok(kelvin)
}

pub fn kelvin_to_celsius(kelvin: f64) -> SciResult<f64> {
    if kelvin < 0.0 {
        return Err(SciError::DomainError("temperature below absolute zero"));
    }
    Ok(kelvin - 273.15)
}

pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    (celsius * 9.0 / 5.0) + 32.0
}

pub fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

pub fn meters_to_kilometers(meters: f64) -> f64 {
    meters / 1_000.0
}

pub fn kilometers_to_meters(kilometers: f64) -> f64 {
    kilometers * 1_000.0
}

pub fn joules_to_calories(joules: f64) -> f64 {
    joules / 4.184
}

pub fn calories_to_joules(calories: f64) -> f64 {
    calories * 4.184
}

pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees.to_radians()
}

pub fn radians_to_degrees(radians: f64) -> f64 {
    radians.to_degrees()
}
