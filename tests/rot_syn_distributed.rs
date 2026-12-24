use std::num::NonZeroU16;

use approxim::assert_abs_diff_eq;
use stem_machine::prelude::*;

#[path = "../examples/fls_364_v1/assemblies.rs"]
mod assemblies;

fn create_fls_364_v1() -> RotMachine {
    let (stator, rotor) = assemblies::build();
    RotMachine::new("FLS-364 V1".into(), stator, rotor).expect("valid machine")
}

#[test]
fn test_mass_and_inertia() {
    let motor = create_fls_364_v1();

    assert_abs_diff_eq!(
        motor.stator().winding_mass().eval(&[]).get::<kilogram>(),
        5.4534,
        epsilon = 1e-3
    );

    let winding_mass: VarQuantity<Mass> = motor
        .stator()
        .winding()
        .expect("has winding")
        .coil_properties_iter(motor.stator().core().as_core_ref())
        .map(|cp| VarQuantity::from(cp.volume()) * cp.material().mass_density())
        .sum();
    assert_abs_diff_eq!(
        motor.stator().winding_mass().eval(&[]).get::<kilogram>(),
        winding_mass.eval(&[]).get::<kilogram>(),
        epsilon = 1e-3
    );

    assert_abs_diff_eq!(
        motor.stator().mass().eval(&[]).get::<kilogram>(),
        15.564,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor.rotor().mass().eval(&[]).get::<kilogram>(),
        10.033,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor.mass().eval(&[]).get::<kilogram>(),
        25.598,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor.inertia().eval(&[]).get::<kilogram_square_meter>() * 1e3,
        17.106,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .rotor()
            .inertia()
            .eval(&[])
            .get::<kilogram_square_meter>()
            * 1e3,
        17.106,
        epsilon = 1e-3
    );
}

#[cfg(feature = "cairo")]
#[test]
fn test_plot_fls_364_v1() {
    use cairo_viewport::*;

    let motor = create_fls_364_v1();

    let view = Viewport::from_bounded_entity(motor.stator().core().shape(), SideLength::Long(500));
    let path = std::path::Path::new("tests/img/fls_364_v1.png");

    let stator_zone_config = ZoneDrawablesConfig::new(
        ZoneBackgroundColor::Phase,
        ZoneCenterConfig::Arrow(ZoneArrowConfig::new(false, 0.8, None)),
        true,
    );
    let rotor_zone_config =
        ZoneDrawablesConfig::new(ZoneBackgroundColor::Default, ZoneCenterConfig::None, true);

    let callback = |path: &std::path::Path| {
        view.write_to_file(path, |cr| {
            cr.set_source_rgb(1.0, 1.0, 1.0);
            cr.paint()?;

            for d in motor.stator().drawables(&stator_zone_config, true) {
                d.draw(cr)?;
            }

            for d in motor.rotor().drawables(&rotor_zone_config, true) {
                d.draw(cr)?;
            }

            Ok(())
        })
    };
    assert!(compare_or_create(path, callback, 0.99).is_ok());
}

#[test]
fn test_inductance() {
    let motor = create_fls_364_v1();

    assert_abs_diff_eq!(
        motor
            .stator()
            .main_inductance(NonZeroU16::MIN, SpatialOrder::Electrical(1))
            .eval(&[])
            .get::<millihenry>(),
        235.123,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .slot_leakage_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        2.8839,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .end_winding_leakage_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        1.3645,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .air_gap_leakage_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        3.3061,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .air_gap_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        238.4298,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        242.6783,
        epsilon = 1e-3
    );

    // Compare to direct calculation via the winding
    let wdg = motor.stator().winding().expect("has winding");
    assert_abs_diff_eq!(
        motor
            .stator()
            .main_inductance(NonZeroU16::MIN, SpatialOrder::Electrical(1))
            .eval(&[])
            .get::<millihenry>(),
        wdg.main_inductance(
            motor.stator().core().as_core_ref(),
            NonZeroU16::MIN,
            SpatialOrder::Electrical(1),
            motor.effective_air_gap()
        )
        .eval(&[])
        .get::<millihenry>(),
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .slot_leakage_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        wdg.slot_leakage_inductance(
            motor.stator().core().as_core_ref(),
            NonZeroU16::MIN,
            motor.effective_air_gap()
        )
        .eval(&[])
        .get::<millihenry>(),
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .end_winding_leakage_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        wdg.end_winding_leakage_inductance(
            motor.stator().core().as_core_ref(),
            NonZeroU16::MIN,
            motor.effective_air_gap()
        )
        .eval(&[])
        .get::<millihenry>(),
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .air_gap_leakage_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        wdg.air_gap_leakage_inductance(
            motor.stator().core().as_core_ref(),
            NonZeroU16::MIN,
            motor.effective_air_gap()
        )
        .eval(&[])
        .get::<millihenry>(),
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .air_gap_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        wdg.air_gap_inductance(
            motor.stator().core().as_core_ref(),
            NonZeroU16::MIN,
            motor.effective_air_gap()
        )
        .eval(&[])
        .get::<millihenry>(),
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        wdg.inductance(
            motor.stator().core().as_core_ref(),
            NonZeroU16::MIN,
            motor.effective_air_gap()
        )
        .eval(&[])
        .get::<millihenry>(),
        epsilon = 1e-3
    );

    assert_abs_diff_eq!(
        motor
            .rotor()
            .main_inductance(NonZeroU16::MIN, SpatialOrder::Electrical(1))
            .eval(&[])
            .get::<microhenry>(),
        18.643,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .rotor()
            .slot_leakage_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<microhenry>(),
        0.1919,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .rotor()
            .end_winding_leakage_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<microhenry>(),
        0.0243,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .rotor()
            .air_gap_leakage_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<microhenry>(),
        0.3161,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .rotor()
            .air_gap_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<microhenry>(),
        18.959,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .rotor()
            .inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<microhenry>(),
        19.17584,
        epsilon = 1e-3
    );
}

fn resistance_assessment(machine: &RotMachine) {
    // Check the calculated phase resistance
    assert_abs_diff_eq!(
        machine
            .stator()
            .resistance(NonZeroU16::MIN)
            .eval(&[ThermodynamicTemperature::new::<degree_celsius>(20.0).into()])
            .get::<ohm>(),
        1.0156,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        machine
            .stator()
            .resistance(NonZeroU16::MIN)
            .eval(&[ThermodynamicTemperature::new::<degree_celsius>(120.0).into()])
            .get::<ohm>(),
        1.4148,
        epsilon = 1e-3
    );

    assert_abs_diff_eq!(
        machine
            .rotor()
            .resistance(NonZeroU16::MIN)
            .eval(&[ThermodynamicTemperature::new::<degree_celsius>(20.0).into()])
            .get::<microohm>(),
        97.029,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        machine
            .rotor()
            .resistance(NonZeroU16::MIN)
            .eval(&[ThermodynamicTemperature::new::<degree_celsius>(120.0).into()])
            .get::<microohm>(),
        135.1619,
        epsilon = 1e-3
    );

    // Compare to direct calculation via the winding
    {
        let wdg = machine.stator().winding().expect("has winding");

        let conditions = &[ThermodynamicTemperature::new::<degree_celsius>(20.0).into()];
        assert_abs_diff_eq!(
            machine
                .stator()
                .resistance(NonZeroU16::MIN)
                .eval(conditions)
                .get::<ohm>(),
            wdg.resistance(machine.stator().core().as_core_ref(), NonZeroU16::MIN)
                .eval(conditions)
                .get::<ohm>(),
            epsilon = 1e-3
        );

        let conditions = &[ThermodynamicTemperature::new::<degree_celsius>(120.0).into()];
        assert_abs_diff_eq!(
            machine
                .stator()
                .resistance(NonZeroU16::MIN)
                .eval(conditions)
                .get::<ohm>(),
            wdg.resistance(machine.stator().core().as_core_ref(), NonZeroU16::MIN)
                .eval(conditions)
                .get::<ohm>(),
            epsilon = 1e-3
        );
    }
    {
        let wdg = machine.rotor().winding().expect("has winding");

        let conditions = &[ThermodynamicTemperature::new::<degree_celsius>(20.0).into()];
        assert_abs_diff_eq!(
            machine
                .rotor()
                .resistance(NonZeroU16::MIN)
                .eval(conditions)
                .get::<microohm>(),
            wdg.resistance(machine.rotor().core().as_core_ref(), NonZeroU16::MIN)
                .eval(conditions)
                .get::<microohm>(),
            epsilon = 1e-3
        );

        let conditions = &[ThermodynamicTemperature::new::<degree_celsius>(120.0).into()];
        assert_abs_diff_eq!(
            machine
                .rotor()
                .resistance(NonZeroU16::MIN)
                .eval(conditions)
                .get::<microohm>(),
            wdg.resistance(machine.rotor().core().as_core_ref(), NonZeroU16::MIN)
                .eval(conditions)
                .get::<microohm>(),
            epsilon = 1e-3
        );
    }
}

#[test]
fn test_resistance() {
    resistance_assessment(&create_fls_364_v1())
}

#[test]
fn test_slot_fill_factor() {
    let motor = create_fls_364_v1();

    for slot in 0..36 {
        assert_abs_diff_eq!(
            motor.stator().slot_fill_factor_conductor_at(slot),
            0.434,
            epsilon = 1e-3
        );
        assert_abs_diff_eq!(
            motor.stator().slot_fill_factor_overall_at(slot),
            0.574,
            epsilon = 1e-3
        );
    }

    for slot in 0..28 {
        assert_abs_diff_eq!(
            motor.rotor().slot_fill_factor_conductor_at(slot),
            0.851,
            epsilon = 1e-3
        );
        assert_abs_diff_eq!(
            motor.rotor().slot_fill_factor_overall_at(slot),
            0.851,
            epsilon = 1e-3
        );
    }
}

#[cfg(feature = "serde")]
mod serde_test {
    use super::*;
    use serde_mosaic::{DatabaseManager, SerdeYaml};

    fn create_dbm() -> DatabaseManager {
        DatabaseManager::open("stem_test_database/src", SerdeYaml).expect("must exist")
    }

    #[test]
    fn untagged_rotary_round_trip() {
        let machine = create_fls_364_v1();
        let stator = machine.stator().clone();
        let yaml = serde_yaml::to_string(&Assembly::Rot(stator.clone())).unwrap();
        assert_eq!(yaml, serde_yaml::to_string(&stator).unwrap());
        let Assembly::Rot(restored) = serde_yaml::from_str(&yaml).unwrap() else {
            panic!("expected a rotary assembly");
        };
        assert_eq!(restored.slots(), stator.slots());

        let yaml = serde_yaml::to_string(&Machine::Rot(machine.clone())).unwrap();
        assert_eq!(yaml, serde_yaml::to_string(&machine).unwrap());
        let Machine::Rot(restored) = serde_yaml::from_str(&yaml).unwrap() else {
            panic!("expected a rotary machine");
        };
        assert_eq!(restored.name(), machine.name());
        resistance_assessment(&restored);
    }

    #[test]
    fn test_resistance() {
        let machine: RotMachine = create_dbm().read("FLS-364 V1").unwrap();
        resistance_assessment(&machine)
    }
}
