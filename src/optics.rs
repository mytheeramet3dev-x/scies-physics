use crate::errors::{SciError, SciResult};

pub fn magnification(image_height: f64, object_height: f64) -> f64 {
    image_height / object_height
}

pub fn mirror_equation(focal_length: f64, object_distance: f64) -> SciResult<f64> {
    if focal_length == object_distance {
        return Err(SciError::DivisionByZero);
    }
    Ok(1.0 / ((1.0 / focal_length) - (1.0 / object_distance)))
}

pub fn lens_equation(focal_length: f64, object_distance: f64) -> SciResult<f64> {
    if focal_length == object_distance {
        return Err(SciError::DivisionByZero);
    }
    Ok(1.0 / ((1.0 / focal_length) - (1.0 / object_distance)))
}

pub fn snells_law_theta2(n1: f64, theta1_radians: f64, n2: f64) -> SciResult<f64> {
    let ratio = (n1 / n2) * theta1_radians.sin();
    if !(-1.0..=1.0).contains(&ratio) {
        return Err(SciError::DomainError("total internal reflection"));
    }
    Ok(ratio.asin())
}
