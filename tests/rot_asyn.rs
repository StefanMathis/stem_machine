use std::{f64::consts::PI, num::NonZeroU16, sync::Arc};

use approxim::assert_abs_diff_eq;
use stem_machine::prelude::*;

fn create_hef_112l4() -> RotMachine {
    let mut conductor_material = Material::default();
    conductor_material.set_electrical_resistivity(
        VarQuantity::new(
            unary::FirstOrderTaylor::new(
                DynQuantity::new(1e-6 / 56.0, PredefUnit::ElectricalResistivity),
                DynQuantity::new(0.00393, PredefUnit::None)
                    / DynQuantity::new(1.0, PredefUnit::Temperature),
                DynQuantity::new(293.15, PredefUnit::Temperature),
            )
            .expect("valid resistivity"),
        )
        .expect("valid quantity"),
    );
    conductor_material
        .set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(8920.0).into());

    let mut core_material = Material::default();
    core_material.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(7650.0).into());

    let mut magnet_material = Material::default();
    magnet_material.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(4950.0).into());

    let mat = Arc::new(conductor_material);
    let wire = StrandedWire::new(vec![WireGroup {
        wire: Arc::new(
            RoundWire::new(
                mat.clone(),
                Length::new::<millimeter>(0.63),
                Length::new::<millimeter>(0.0),
                Length::new::<millimeter>(0.04725),
            )
            .expect("valid wire"),
        ),
        number_wires: 3.try_into().expect("not zero"),
    }])
    .expect("valid wire");

    let stator_winding = DistributedWinding::new(DistributedBuilder {
        slots: NonZeroU16::new(36).expect("not zero"),
        pole_pairs: NonZeroU16::new(2).expect("not zero"),
        phases: NonZeroU16::new(3).expect("not zero"),
        layers: NonZeroU16::new(1).expect("not zero"),
        winding_table_constructor: WindingTableConstructor::Tingley,
        turns_per_coil: 42.try_into().expect("not zero"),
        parallel_paths: 1.try_into().expect("not zero"),
        connection: Connection::Star,
        end_winding_leakage_coefficient: 0.25,
        wire: Arc::new(wire),
        end_winding_half_turn_length_override: None,
        coil_throw_reduction: 0,
        zone_shift: 0,
        concentric_coils: false,
    })
    .expect("valid winding");

    let material = Arc::new(core_material);

    let stator_slot = SemiTrapezoidSlot::try_from(SemiTrapezoidWithoutSlopesBuilder {
        opening_width: Length::new::<millimeter>(2.5),
        opening_height: Length::new::<millimeter>(0.62),
        consider_tooth_tip_leakage: true,
        top_radius: Length::new::<millimeter>(1.0),
        opening_radius: Length::new::<millimeter>(0.0),
        bottom_radius: Length::new::<millimeter>(1.2),
        bottom_width: Length::new::<millimeter>(6.91),
        height: Length::new::<millimeter>(17.3),
        slot_angle: 10.0 / 180.0 * PI,
    })
    .expect("valid slot");

    let stator_core = RotCore::new(RotCoreBuilder {
        air_gap_radius: Length::new::<millimeter>(51.5),
        yoke_radius: Length::new::<millimeter>(85.0),
        axial_length: Length::new::<millimeter>(165.0),
        axial_coil_overhang: Length::new::<millimeter>(6.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: material.clone(),
        pole_pairs: NonZeroU16::new(2).expect("not zero"),
        air_gap: Box::new(SlottedAirGap::new(
            NonZeroU16::new(36).expect("not zero"),
            false,
            CarterFactorModel::Bin12,
            Arc::new(stator_slot),
        )),
        flux_barrier: None,
    })
    .expect("valid core");

    let stator = RotAssembly::new(stator_core, Some(Arc::new(stator_winding)), None, None)
        .expect("valid assembly");

    let mut conductor_material = Material::default();
    conductor_material.set_electrical_resistivity(
        VarQuantity::new(
            unary::FirstOrderTaylor::new(
                DynQuantity::new(1e-6 / 37.0, PredefUnit::ElectricalResistivity),
                DynQuantity::new(0.004, PredefUnit::None)
                    / DynQuantity::new(1.0, PredefUnit::Temperature),
                DynQuantity::new(293.15, PredefUnit::Temperature),
            )
            .expect("valid resistivity"),
        )
        .expect("valid quantity"),
    );
    conductor_material
        .set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(2700.0).into());

    let rotor_winding = SquirrelCageWinding::new(SquirrelCageBuilder {
        slots: NonZeroU16::new(28).expect("not zero"),
        pole_pairs: NonZeroU16::new(2).expect("not zero"),
        end_winding_leakage_coefficient: 0.35,
        wire: Arc::new(CastWire::new(Arc::new(conductor_material))),
        end_ring_width: Length::new::<millimeter>(11.0),
        end_ring_height: Length::new::<millimeter>(22.0),
        consider_current_displacement: true,
    })
    .expect("valid winding");

    let rotor_slot = SemiTrapezoidSlot::try_from(SemiTrapezoidWithoutSlopesBuilder {
        opening_width: Length::new::<millimeter>(1.1),
        opening_height: Length::new::<millimeter>(0.68),
        consider_tooth_tip_leakage: true,
        top_radius: Length::new::<millimeter>(1.88),
        opening_radius: Length::new::<millimeter>(0.0),
        bottom_radius: Length::new::<millimeter>(0.48639178672308433),
        bottom_width: Length::new::<millimeter>(0.9727835734461687),
        height: Length::new::<millimeter>(17.93),
        slot_angle: -PI / 14.0,
    })
    .expect("valid slot");

    let rotor_core = RotCore::new(RotCoreBuilder {
        air_gap_radius: Length::new::<millimeter>(51.25),
        yoke_radius: Length::new::<millimeter>(19.0),
        axial_length: Length::new::<millimeter>(165.0),
        axial_coil_overhang: Length::new::<millimeter>(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material,
        pole_pairs: NonZeroU16::new(2).expect("not zero"),
        air_gap: Box::new(SlottedAirGap::new(
            NonZeroU16::new(28).expect("not zero"),
            false,
            CarterFactorModel::Bin12,
            Arc::new(rotor_slot),
        )),
        flux_barrier: None,
    })
    .expect("valid core");

    let rotor = RotAssembly::new(rotor_core, Some(Arc::new(rotor_winding)), None, None)
        .expect("valid assembly");

    RotMachine::new("HEFIE2 112L-4".into(), stator, rotor).expect("valid machine")
}

fn resistance_assessment(machine: &RotMachine) {
    // Check the calculated phase resistance
    assert_abs_diff_eq!(
        machine
            .stator()
            .resistance(NonZeroU16::MIN)
            .eval(&[ThermodynamicTemperature::new::<degree_celsius>(20.0).into()])
            .get::<ohm>(),
        2.8347,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        machine
            .stator()
            .resistance(NonZeroU16::MIN)
            .eval(&[ThermodynamicTemperature::new::<degree_celsius>(120.0).into()])
            .get::<ohm>(),
        3.9487,
        epsilon = 1e-3
    );

    assert_abs_diff_eq!(
        machine
            .rotor()
            .resistance(NonZeroU16::MIN)
            .eval(&[ThermodynamicTemperature::new::<degree_celsius>(20.0).into()])
            .get::<microohm>(),
        105.417,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        machine
            .rotor()
            .resistance(NonZeroU16::MIN)
            .eval(&[ThermodynamicTemperature::new::<degree_celsius>(120.0).into()])
            .get::<microohm>(),
        147.584,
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
fn test_air_gap() {
    let motor = create_hef_112l4();
    assert!(motor.stator().is_symmetric());
    assert!(motor.rotor().is_symmetric());
    assert!(motor.is_symmetric());
    assert!(!motor.is_synchronous());

    assert_abs_diff_eq!(
        motor.core_air_gap().get::<millimeter>(),
        0.25,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor.geometric_air_gap().get::<millimeter>(),
        0.25,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor.effective_air_gap().get::<millimeter>(),
        0.321,
        epsilon = 1e-3
    );
}

#[test]
fn test_resistance() {
    resistance_assessment(&&create_hef_112l4())
}

#[cfg(feature = "cairo")]
#[test]
fn test_plot_hef_112l4() {
    use cairo_viewport::*;

    let motor = create_hef_112l4();

    let view = Viewport::from_bounded_entity(motor.stator().core().shape(), SideLength::Long(500));
    let path = std::path::Path::new("tests/img/hefie2_112l4.png");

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
    assert!(compare_or_create(path, &callback, 0.99).is_ok());
}

#[cfg(feature = "serde")]
mod serde_test {
    use super::*;
    use serde_mosaic::*;

    fn create_dbm() -> DatabaseManager {
        return DatabaseManager::open("stem_test_database/src", SerdeYaml).expect("must exist");
    }

    #[test]
    fn test_resistance() {
        let machine: RotMachine = create_dbm().read("HEFIE2 112L-4").unwrap();
        resistance_assessment(&machine)
    }
}
