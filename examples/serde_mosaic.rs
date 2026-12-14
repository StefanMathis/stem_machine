//! Run `git submodule update --init stem_test_database` from the crate
//! directory, then `cargo run --features serde --example serde_mosaic`.

use std::{num::NonZeroU16, path::Path};

use serde_mosaic::{DatabaseManager, SerdeYaml};
use stem_machine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("stem_test_database/src");
    let mut database = DatabaseManager::open(path, SerdeYaml)?;

    // RotMachine/MEAS-Servo.yaml specifies the conductor material by name.
    // The database manager looks up its properties in Material/Copper.yaml.
    let motor: RotMachine = database.read("MEAS-Servo")?;

    // Copper.yaml defines the resistivity as a function of temperature.
    let phase = NonZeroU16::new(1).expect("not zero");
    let resistance = motor.stator().resistance(phase);
    for t in [20.0, 120.0] {
        let temperature = ThermodynamicTemperature::new::<degree_celsius>(t);
        let r = resistance.eval(&[temperature.into()]).get::<ohm>();
        println!("Stator phase resistance at {t} °C: {r:.4} Ω");
    }
    Ok(())
}
