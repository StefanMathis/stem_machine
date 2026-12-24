use std::{f64::consts::PI, num::NonZeroU16, sync::Arc};

use approxim::assert_abs_diff_eq;
use stem_machine::prelude::*;

fn create_meas_servo() -> RotMachine {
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
    magnet_material.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(8300.0).into());

    let wire = SffWire::new(Arc::new(conductor_material), 0.375, 0.4).expect("valid wire");

    let winding = ToothCoilWinding::new(ToothCoilBuilder {
        slots: NonZeroU16::new(12).expect("not zero"),
        pole_pairs: NonZeroU16::new(5).expect("not zero"),
        phases: NonZeroU16::new(3).expect("not zero"),
        layers: NonZeroU16::new(2).expect("not zero"),
        winding_table_constructor: WindingTableConstructor::Tingley,
        turns_per_coil: 50.try_into().expect("not zero"),
        parallel_paths: 1.try_into().expect("not zero"),
        connection: Connection::Star,
        end_winding_leakage_coefficient: 0.25,
        wire: Arc::new(wire),
        end_winding_half_turn_length_override: None,
    })
    .expect("valid winding");

    let material = Arc::new(core_material);

    let slot = OpenTrapezoidSlot::try_from(OpenTrapezoidWithoutSlopesBuilder {
        opening_width: Length::new::<millimeter>(9.6),
        side_height: Length::new::<millimeter>(19.0),
        opening_height: Length::new::<millimeter>(1.0),
        slot_angle: 30.0 / 180.0 * PI,
        bottom_radius: Length::new::<millimeter>(0.0),
        consider_tooth_tip_leakage: false,
    })
    .expect("valid slot");

    let stator_core = RotCore::new(RotCoreBuilder {
        air_gap_radius: Length::new::<millimeter>(37.5),
        yoke_radius: Length::new::<millimeter>(63.0),
        axial_length: Length::new::<millimeter>(60.0),
        axial_coil_overhang: Length::new::<millimeter>(6.0),
        skew_angle: 0.0,
        iron_fill_factor: 1.0,
        material: material.clone(),
        pole_pairs: NonZeroU16::new(5).expect("not zero"),
        air_gap: Box::new(SlottedAirGap::new(
            NonZeroU16::new(12).expect("not zero"),
            false,
            CarterFactorModel::Bin12,
            Arc::new(slot),
        )),
        flux_barrier: None,
    })
    .expect("valid core");

    let stator =
        RotAssembly::new(stator_core, Some(Arc::new(winding)), None, None).expect("valid assembly");

    let rotor_core = RotCore::new(RotCoreBuilder {
        air_gap_radius: Length::new::<millimeter>(31.5),
        yoke_radius: Length::new::<millimeter>(11.5),
        axial_length: Length::new::<millimeter>(60.0),
        axial_coil_overhang: Length::new::<millimeter>(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 1.0,
        material,
        pole_pairs: NonZeroU16::new(5).expect("not zero"),
        air_gap: Box::new(StraightIndentsAirGap {
            num_segments: 1.try_into().expect("not zero"),
            indent_width: Length::new::<millimeter>(5.8),
            indent_depth: Length::new::<millimeter>(0.0),
            indents_per_pole: 3.try_into().expect("not zero"),
        }),
        flux_barrier: None,
    })
    .expect("valid core");

    let magnet = BlockMagnet::new(
        Length::new::<millimeter>(20.0),
        Length::new::<millimeter>(5.8),
        Length::new::<millimeter>(5.0),
        Length::new::<millimeter>(0.0),
        Arc::new(magnet_material),
    )
    .expect("valid magnet");
    let surface_magnet_assembly = MagnetAssembly::new(
        magnet,
        3.try_into().expect("not zero"),
        3.try_into().expect("not zero"),
    );

    let rotor = RotAssembly::new(rotor_core, None, Some(surface_magnet_assembly), None)
        .expect("valid assembly");

    RotMachine::new("MEAS-Servo".into(), stator, rotor).expect("valid machine")
}

fn create_msd_1510_dl() -> RotMachine {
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
    magnet_material.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(8300.0).into());

    let wire = SffWire::new(Arc::new(conductor_material), 0.375, 0.4).expect("valid wire");

    let winding = ToothCoilWinding::new(ToothCoilBuilder {
        slots: NonZeroU16::new(15).expect("not zero"),
        pole_pairs: NonZeroU16::new(5).expect("not zero"),
        phases: NonZeroU16::new(3).expect("not zero"),
        layers: NonZeroU16::new(2).expect("not zero"),
        winding_table_constructor: WindingTableConstructor::Tingley,
        turns_per_coil: 93.try_into().expect("not zero"),
        parallel_paths: 1.try_into().expect("not zero"),
        connection: Connection::Star,
        end_winding_leakage_coefficient: 0.25,
        wire: Arc::new(wire),
        end_winding_half_turn_length_override: None,
    })
    .expect("valid winding");

    let material = Arc::new(core_material);

    let slot = SemiTrapezoidSlot::try_from(SemiTrapezoidFromToothWidthRotWithoutSlopesBuilder {
        opening_width: Length::new::<millimeter>(4.0),
        side_height: Length::new::<millimeter>(18.35),
        opening_height: Length::new::<millimeter>(1.0),
        tooth_width: Length::new::<millimeter>(7.4),
        consider_tooth_tip_leakage: false,
        air_gap_radius: Length::new::<millimeter>(38.2),
        yoke_radius: Length::new::<millimeter>(63.0),
        slots: 15.try_into().expect("not zero"),
        top_radius: Length::new::<millimeter>(0.0),
        opening_radius: Length::new::<millimeter>(0.0),
        bottom_radius: Length::new::<millimeter>(0.0),
    })
    .expect("valid slot");

    let stator_core = RotCore::new(RotCoreBuilder {
        air_gap_radius: Length::new::<millimeter>(38.2),
        yoke_radius: Length::new::<millimeter>(63.0),
        axial_length: Length::new::<millimeter>(60.0),
        axial_coil_overhang: Length::new::<millimeter>(6.0),
        skew_angle: 15.0 * PI / 180.0,
        iron_fill_factor: 1.0,
        material: material.clone(),
        pole_pairs: NonZeroU16::new(5).expect("not zero"),
        air_gap: Box::new(SlottedAirGap::new(
            NonZeroU16::new(15).expect("not zero"),
            false,
            CarterFactorModel::Bin12,
            Arc::new(slot),
        )),
        flux_barrier: None,
    })
    .expect("valid core");

    let stator =
        RotAssembly::new(stator_core, Some(Arc::new(winding)), None, None).expect("valid assembly");

    let rotor_core = RotCore::new(RotCoreBuilder {
        air_gap_radius: Length::new::<millimeter>(34.5),
        yoke_radius: Length::new::<millimeter>(11.5),
        axial_length: Length::new::<millimeter>(60.0),
        axial_coil_overhang: Length::new::<millimeter>(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 1.0,
        material,
        pole_pairs: NonZeroU16::new(5).expect("not zero"),
        air_gap: Box::new(StraightIndentsAirGap {
            num_segments: 1.try_into().expect("not zero"),
            indent_width: Length::new::<millimeter>(5.8),
            indent_depth: Length::new::<millimeter>(0.0),
            indents_per_pole: 3.try_into().expect("not zero"),
        }),
        flux_barrier: None,
    })
    .expect("valid core");

    let magnet = BlockMagnet::new(
        Length::new::<millimeter>(20.0),
        Length::new::<millimeter>(5.8),
        Length::new::<millimeter>(2.0),
        Length::new::<millimeter>(0.0),
        Arc::new(magnet_material),
    )
    .expect("valid magnet");
    let surface_magnet_assembly = MagnetAssembly::new(
        magnet,
        3.try_into().expect("not zero"),
        3.try_into().expect("not zero"),
    );

    let rotor = RotAssembly::new(
        rotor_core,
        None,
        Some(surface_magnet_assembly),
        Some(
            SleeveParams::new(Arc::new(Default::default()), Length::new::<millimeter>(0.5))
                .expect("not negative"),
        ),
    )
    .expect("valid assembly");

    RotMachine::new("MSD-15s10p DL".into(), stator, rotor).expect("valid machine")
}

fn resistance_assessment(machine: &RotMachine) {
    // Check the calculated phase resistance
    assert_abs_diff_eq!(
        machine
            .stator()
            .resistance(NonZeroU16::MIN)
            .eval(&[ThermodynamicTemperature::new::<degree_celsius>(20.0).into()])
            .get::<ohm>(),
        0.6255,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        machine
            .stator()
            .resistance(NonZeroU16::MIN)
            .eval(&[ThermodynamicTemperature::new::<degree_celsius>(120.0).into()])
            .get::<ohm>(),
        0.8713,
        epsilon = 1e-3
    );

    // Compare to direct calculation via the winding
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

#[test]
fn test_resistance() {
    resistance_assessment(&create_meas_servo())
}

#[test]
fn test_inductance() {
    let motor = create_meas_servo();

    assert_abs_diff_eq!(
        motor
            .stator()
            .main_inductance(NonZeroU16::MIN, SpatialOrder::Electrical(1))
            .eval(&[])
            .get::<millihenry>(),
        1.3656,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .slot_leakage_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        1.8424,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .end_winding_leakage_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        0.2124,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .air_gap_leakage_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        1.3224,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .air_gap_inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        2.6880,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        4.7429,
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
            .get::<millihenry>(),
        0.0,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .rotor()
            .inductance(NonZeroU16::MIN)
            .eval(&[])
            .get::<millihenry>(),
        0.0,
        epsilon = 1e-3
    );
}

#[test]
fn rotary_air_gap_windings() {
    let mm = Length::new::<millimeter>;
    let winding = ToothCoilWinding::new(ToothCoilMinimalBuilder {
        slots: NonZeroU16::new(15).unwrap(),
        pole_pairs: NonZeroU16::new(5).unwrap(),
        phases: NonZeroU16::new(3).unwrap(),
        layers: NonZeroU16::new(2).unwrap(),
        winding_table_constructor: WindingTableConstructor::Tingley,
    })
    .unwrap();
    let winding = Arc::new(winding);
    let assembly = |radius, yoke, height| {
        let core = RotCore::new(RotCoreBuilder {
            air_gap_radius: mm(radius),
            yoke_radius: mm(yoke),
            axial_length: mm(60.0),
            axial_coil_overhang: mm(0.0),
            skew_angle: 0.0,
            iron_fill_factor: 1.0,
            material: Arc::default(),
            pole_pairs: winding.pole_pairs(),
            air_gap: Box::new(PlainAirGap {
                slots: winding.slots().get(),
                winding_coverage: 0.6,
                air_gap_winding_height: mm(height),
                ..Default::default()
            }),
            flux_barrier: None,
        })
        .unwrap();
        let sleeve = SleeveParams::new(Arc::default(), mm(0.5)).unwrap();
        RotAssembly::new(core, Some(winding.clone()), None, Some(sleeve))
    };
    let outer = assembly(40.0, 60.0, 2.0).unwrap();
    let inner = assembly(35.0, 20.0, 1.0).unwrap();
    assert_abs_diff_eq!(
        outer.air_gap_radius().get::<millimeter>(),
        37.5,
        epsilon = 1e-12
    );
    assert_abs_diff_eq!(
        inner.air_gap_radius().get::<millimeter>(),
        36.5,
        epsilon = 1e-12
    );
    let sleeve = outer.sleeve().unwrap();
    assert_abs_diff_eq!(
        sleeve.surface_area().get::<square_millimeter>(),
        PI * (38.0_f64.powi(2) - 37.5_f64.powi(2)),
        epsilon = 1e-11
    );
    let machine = RotMachine::new("Outer rotor".into(), inner, outer.clone()).unwrap();
    assert_abs_diff_eq!(
        machine.geometric_air_gap().get::<millimeter>(),
        1.0,
        epsilon = 1e-12
    );
    assert_abs_diff_eq!(
        machine.core_air_gap().get::<millimeter>(),
        5.0,
        epsilon = 1e-12
    );
    // Increasing the inner winding height by 2 mm consumes more than the clearance.
    assert!(RotMachine::new("Overlap".into(), outer, assembly(35.0, 20.0, 3.0).unwrap()).is_err());
    // The winding fits inside the bore, but the sleeve would cross the axis.
    assert!(assembly(40.0, 60.0, 39.75).is_err());
}

#[test]
fn test_air_gap() {
    let motor = create_meas_servo();
    assert!(motor.is_symmetric());
    assert!(motor.is_synchronous());

    assert_abs_diff_eq!(
        motor.core_air_gap().get::<millimeter>(),
        6.0,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor.geometric_air_gap().get::<millimeter>(),
        1.0,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor.effective_air_gap().get::<millimeter>(),
        6.7703,
        epsilon = 1e-3
    );
}

#[test]
fn test_mass_and_inertia() {
    let motor = create_meas_servo();

    assert_abs_diff_eq!(
        motor.stator().mass().eval(&[]).get::<kilogram>(),
        3.1542,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor.rotor().mass().eval(&[]).get::<kilogram>(),
        1.6662,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor.mass().eval(&[]).get::<kilogram>(),
        4.8204,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor.inertia().eval(&[]).get::<kilogram_square_meter>() * 1e3,
        0.6972,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .rotor()
            .inertia()
            .eval(&[])
            .get::<kilogram_square_meter>()
            * 1e3,
        0.6972,
        epsilon = 1e-3
    );
}

#[test]
fn test_skew_angle() {
    let motor = create_msd_1510_dl();

    assert_eq!(motor.skew_angle(), 15.0 * PI / 180.0);

    assert_abs_diff_eq!(
        motor.stator().core().axial_length().get::<millimeter>(),
        60.0,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        motor
            .stator()
            .core()
            .axial_coil_length()
            .get::<millimeter>(),
        62.1165,
        epsilon = 1e-3
    );
}

#[test]
fn test_sleeve() {
    let motor = create_msd_1510_dl();

    let rotor_sleeve = motor.rotor().sleeve().unwrap();

    assert_abs_diff_eq!(
        rotor_sleeve.air_gap_length().get::<millimeter>(),
        232.477,
        epsilon = 1e-3
    );
    // The sleeve covers the 2 mm magnets on the 34.5 mm core.
    let area = PI * (37.0_f64.powi(2) - 36.5_f64.powi(2));
    assert_abs_diff_eq!(
        rotor_sleeve.surface_area().get::<square_millimeter>(),
        area,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        rotor_sleeve.volume().get::<cubic_millimeter>(),
        area * 60.0,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        rotor_sleeve.mass().eval(&[]).get::<gram>(),
        area * 60.0 / 1000.0,
        epsilon = 1e-3
    );
}

#[test]
fn test_slot_fill_factor() {
    let motor = create_msd_1510_dl();

    for slot in 0..15 {
        assert_abs_diff_eq!(
            motor.stator().slot_fill_factor_conductor_at(slot),
            0.375,
            epsilon = 1e-3
        );
        assert_abs_diff_eq!(
            motor.stator().slot_fill_factor_overall_at(slot),
            0.4,
            epsilon = 1e-3
        );
    }
}

#[cfg(feature = "cairo")]
#[test]
fn test_plot_meas_servo() {
    use cairo_viewport::*;

    let motor = create_meas_servo();

    let view = Viewport::from_bounded_entity(motor.stator().core().shape(), SideLength::Long(500));
    let path = std::path::Path::new("tests/img/meas_servo.png");

    let zone_config = ZoneDrawablesConfig::new(
        ZoneBackgroundColor::Phase,
        ZoneCenterConfig::Arrow(ZoneArrowConfig::new(false, 0.8, None)),
        true,
    );

    let callback = |path: &std::path::Path| {
        view.write_to_file(path, |cr| {
            cr.set_source_rgb(1.0, 1.0, 1.0);
            cr.paint()?;

            for d in motor.stator().drawables(&zone_config, true) {
                d.draw(cr)?;
            }

            for d in motor.rotor().drawables(&zone_config, true) {
                d.draw(cr)?;
            }

            Ok(())
        })
    };
    assert!(compare_or_create(path, callback, 0.99).is_ok());
}

#[cfg(feature = "cairo")]
#[test]
fn test_plot_msd_1510_dl() {
    use cairo_viewport::*;

    let motor = create_msd_1510_dl();

    let view = Viewport::from_bounded_entity(motor.stator().core().shape(), SideLength::Long(500));
    let path = std::path::Path::new("tests/img/msd_1510_dl.png");

    let zone_config = ZoneDrawablesConfig::new(
        ZoneBackgroundColor::None,
        ZoneCenterConfig::Arrow(ZoneArrowConfig::new(true, 0.8, Some(vec![1.0, -0.5, -0.5]))),
        true,
    );

    let callback = |path: &std::path::Path| {
        view.write_to_file(path, |cr| {
            cr.set_source_rgb(1.0, 1.0, 1.0);
            cr.paint()?;

            for d in motor.stator().drawables(&zone_config, true) {
                d.draw(cr)?;
            }

            for d in motor.rotor().drawables(&zone_config, true) {
                d.draw(cr)?;
            }

            Ok(())
        })
    };
    assert!(compare_or_create(path, callback, 0.99).is_ok());
}

#[cfg(feature = "serde")]
mod serde_test {
    use super::*;
    use serde_mosaic::*;

    fn create_dbm() -> DatabaseManager {
        DatabaseManager::open("stem_test_database/src", SerdeYaml).expect("must exist")
    }

    #[test]
    fn test_resistance() {
        let machine: RotMachine = create_dbm().read("MEAS-Servo").unwrap();
        resistance_assessment(&machine)
    }
}
