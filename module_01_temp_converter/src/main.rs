fn main() {
    let value = match std::env::args().nth(1) {
        Some(val) => val,
        None => {
            println!("Usage: temp_converter <temp> <scale F or C>");
            return;
        }
    };

    let temperature_value = match value.parse::<f64>() {
        Ok(val) => val,
        Err(_) => {
            println!("Error parsing temperature");
            return;
        }
    };

    let scale = match std::env::args().nth(2) {
        Some(val) => val,
        None => {
            println!("Usage: temp_converter <temp> <scale F or C>");
            return;
        }
    };

    let result = match scale.as_str() {
        "F" => fahrenheit_to_celsius(temperature_value),
        "C" => celsius_to_farenheit(temperature_value),
        _ => {
            println!("Unknown temperature scale {}", scale);
            return;
        }
    };

    println!(
        "{:.1} in {} is {:.1} in {}",
        temperature_value,
        scale,
        result,
        if scale.as_str() == "F" { "C" } else { "F" }
    );
}

fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

fn celsius_to_farenheit(f: f64) -> f64 {
    f * 9.0 / 5.0 + 32.0
}
