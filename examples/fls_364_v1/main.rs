use std::num::NonZeroU16;

use stem_machine::prelude::*;

mod assemblies;

fn main() -> Result<(), stem_machine::error::Error> {
    let (stator, rotor) = assemblies::build();
    let motor = RotMachine::new("FLS-364 V1".into(), stator, rotor)?;
    let gap = motor.geometric_air_gap().get::<millimeter>();
    let effective = motor.effective_air_gap().get::<millimeter>();
    println!("Geometric air gap: {gap:.3} mm");
    println!("Effective air gap: {effective:.3} mm");

    let stator = motor.stator();
    let phase = NonZeroU16::new(1).expect("not zero");
    let resistance = stator.resistance(phase);
    for celsius in [20.0, 120.0] {
        let t = ThermodynamicTemperature::new::<degree_celsius>(celsius);
        let r = resistance.eval(&[t.into()]).get::<ohm>();
        println!("Stator phase resistance at {celsius} °C: {r:.4} Ω");
    }

    let leakage = stator.leakage_inductance(phase).eval(&[]);
    println!(
        "Stator phase leakage inductance: {:.4} mH",
        leakage.get::<millihenry>()
    );

    let rotor = motor.rotor();
    let cage = rotor.winding().expect("the rotor has a squirrel cage");
    let magnet_mass = rotor.interior_magnets_mass().eval(&[]);
    println!("Rotor winding slots: {}", cage.slots());
    println!(
        "Mass of interior rotor magnets: {:.4} kg",
        magnet_mass.get::<kilogram>()
    );

    let mass = motor.mass().eval(&[]);
    let inertia = motor.inertia().eval(&[]);
    println!("Mass of both assemblies: {:.3} kg", mass.get::<kilogram>());
    println!(
        "Rotor moment of inertia: {:.6} kg m²",
        inertia.get::<kilogram_square_meter>()
    );
    Ok(())
}
