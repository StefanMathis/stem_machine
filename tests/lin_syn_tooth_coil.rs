use std::{num::NonZeroU16, sync::Arc};

use approxim::assert_abs_diff_eq;
use stem_machine::prelude::*;

fn create_stator() -> LinAssembly {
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

    let wire = SffWire::new(Arc::new(conductor_material), 0.375, 0.4).expect("valid wire");

    let winding = ToothCoilWinding::new(ToothCoilBuilder {
        slots: NonZeroU16::new(12).expect("not zero"),
        pole_pairs: NonZeroU16::new(5).expect("not zero"),
        phases: NonZeroU16::new(3).expect("not zero"),
        layers: NonZeroU16::new(2).expect("not zero"),
        winding_table_constructor: WindingTableConstructor::Tingley,
        turns_per_coil: 10.try_into().expect("not zero"),
        parallel_paths: 1.try_into().expect("not zero"),
        connection: Connection::Star,
        end_winding_leakage_coefficient: 0.25,
        wire: Arc::new(wire),
        end_winding_half_turn_length_override: None,
    })
    .expect("valid winding");

    let stator_slot = RectangularSlot::new(
        Length::new::<millimeter>(10.0),
        Length::new::<millimeter>(2.0),
        Length::new::<millimeter>(12.0),
        Length::new::<millimeter>(1.0),
        true,
    )
    .expect("valid slot");

    let stator_core = LinCore::new(LinCoreBuilder {
        axial_length: Length::new::<millimeter>(165.0),
        axial_coil_overhang: Length::new::<millimeter>(6.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: Arc::new(Material::default()),
        pole_pairs: NonZeroU16::new(5).expect("not zero"),
        air_gap: Box::new(SlottedAirGap::new(
            NonZeroU16::new(12).expect("not zero"),
            true,
            CarterFactorModel::Bin12,
            Arc::new(stator_slot),
        )),
        flux_barrier: None,
        height: Length::new::<millimeter>(20.0),
        width: Length::new::<millimeter>(200.0),
    })
    .expect("valid core");

    let sleeve = SleeveParams::new(
        Arc::new(Material::default()),
        Length::new::<millimeter>(2.0),
    )
    .expect("valid sleeve");

    LinAssembly::new(stator_core, Some(Arc::new(winding)), None, Some(sleeve))
        .expect("valid assembly")
}

fn create_rotor() -> LinAssembly {
    let mut magnet_material = Material::default();
    magnet_material.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(8300.0).into());

    let core = LinCore::new(LinCoreBuilder {
        axial_length: Length::new::<millimeter>(165.0),
        axial_coil_overhang: Length::new::<millimeter>(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: Arc::new(Material::default()),
        pole_pairs: NonZeroU16::new(5).expect("not zero"),
        air_gap: Box::new(PlainAirGap::with_num_segments(0)),
        flux_barrier: None,
        height: Length::new::<millimeter>(10.0),
        width: Length::new::<millimeter>(200.0),
    })
    .expect("valid core");

    let magnet = BlockMagnet::new(
        Length::new::<millimeter>(20.0),
        Length::new::<millimeter>(8.0),
        Length::new::<millimeter>(5.0),
        Length::new::<millimeter>(0.0),
        Arc::new(magnet_material),
    )
    .expect("valid magnet");
    let surface_magnet_assembly = MagnetAssembly::new(
        magnet,
        1.try_into().expect("not zero"),
        2.try_into().expect("not zero"),
    );

    let sleeve = SleeveParams::new(
        Arc::new(Material::default()),
        Length::new::<millimeter>(2.0),
    )
    .expect("valid sleeve");

    LinAssembly::new(core, None, Some(surface_magnet_assembly), Some(sleeve))
        .expect("valid assembly")
}

fn create_machine() -> LinMachine {
    LinMachine::new(
        "Linear machine".into(),
        create_stator(),
        create_rotor(),
        Length::new::<millimeter>(2.0),
    )
    .expect("valid machine")
}

#[cfg(feature = "serde")]
#[test]
fn untagged_linear_round_trip() {
    let machine = create_machine();
    let stator = machine.stator().clone();
    let yaml = serde_yaml::to_string(&Assembly::Lin(stator.clone())).unwrap();
    assert_eq!(yaml, serde_yaml::to_string(&stator).unwrap());
    let Assembly::Lin(restored) = serde_yaml::from_str(&yaml).unwrap() else {
        panic!("expected a linear assembly");
    };
    assert_eq!(restored.slots(), stator.slots());

    let yaml = serde_yaml::to_string(&Machine::Lin(machine.clone())).unwrap();
    assert_eq!(yaml, serde_yaml::to_string(&machine).unwrap());
    let Machine::Lin(restored) = serde_yaml::from_str(&yaml).unwrap() else {
        panic!("expected a linear machine");
    };
    assert_eq!(restored.name(), machine.name());
    assert_eq!(restored.geometric_air_gap(), machine.geometric_air_gap());
}

#[test]
fn air_gap_winding_under_sleeve() {
    let mm = Length::new::<millimeter>;
    let mut stator = LinAssemblyBuilder::from(create_stator());
    let mut core = LinCoreBuilder::from(stator.core);
    core.air_gap = Box::new(PlainAirGap {
        slots: 12,
        starts_in_slot_middle: true,
        air_gap_winding_height: mm(3.0),
        winding_coverage: 0.6,
        ..Default::default()
    });
    stator.core = LinCore::new(core).unwrap();
    let mut machine = LinMachine::new(
        "Air-gap winding".into(),
        stator.clone().try_into().unwrap(),
        create_rotor(),
        mm(2.0),
    )
    .unwrap();

    // 3 mm winding, 2 mm sleeve, 2 mm clearance, 2 mm sleeve, 5 mm magnets.
    assert_abs_diff_eq!(
        machine.core_air_gap().get::<millimeter>(),
        14.0,
        epsilon = 1e-12
    );
    assert_eq!(machine.effective_air_gap(), machine.core_air_gap());
    let sleeve = machine.stator().sleeve().unwrap().shape().bounding_box();
    assert_abs_diff_eq!(sleeve.ymax(), -0.003, epsilon = 1e-15);
    assert_abs_diff_eq!(sleeve.ymin(), -0.005, epsilon = 1e-15);
    assert_eq!(machine.stator().bounding_box().ymin(), sleeve.ymin());
    machine.set_geometric_air_gap(mm(1.0)).unwrap();
    assert_abs_diff_eq!(
        machine.core_air_gap().get::<millimeter>(),
        13.0,
        epsilon = 1e-12
    );
    assert_abs_diff_eq!(
        sleeve.ymin() - machine.rotor().bounding_box().ymax(),
        0.001,
        epsilon = 1e-15
    );

    // On the same core without a winding, the sleeve rests directly on the iron.
    stator.winding = None;
    let bare = LinAssembly::try_from(stator).unwrap();
    assert_eq!(bare.sleeve().unwrap().shape().bounding_box().ymax(), 0.0);
    let machine = LinMachine::new("Unwound".into(), create_rotor(), bare, mm(2.0)).unwrap();
    assert_abs_diff_eq!(
        machine.core_air_gap().get::<millimeter>(),
        11.0,
        epsilon = 1e-12
    );
}

#[test]
fn test_resistance() {
    let machine = create_machine();

    // Check the calculated phase resistance
    assert_abs_diff_eq!(
        machine
            .stator()
            .resistance(NonZeroU16::MIN)
            .eval(&[ThermodynamicTemperature::new::<degree_celsius>(20.0).into()])
            .get::<ohm>(),
        0.1311,
        epsilon = 1e-3
    );
}

#[test]
fn test_bounding_box() {
    let machine = create_machine();

    {
        let mut stator = machine.stator().clone();

        let bb = stator.bounding_box();
        assert_abs_diff_eq!(bb.xmin(), 0.0, epsilon = 1e-6);
        assert_abs_diff_eq!(bb.xmax(), 0.2, epsilon = 1e-6);
        assert_abs_diff_eq!(bb.ymin(), -0.002, epsilon = 1e-6);
        assert_abs_diff_eq!(bb.ymax(), 0.02, epsilon = 1e-6);

        stator.set_is_stator(false);

        let bb = stator.bounding_box();
        assert_abs_diff_eq!(bb.xmin(), 0.0, epsilon = 1e-6);
        assert_abs_diff_eq!(bb.xmax(), 0.2, epsilon = 1e-6);
        assert_abs_diff_eq!(bb.ymin(), -0.031, epsilon = 1e-6);
        assert_abs_diff_eq!(bb.ymax(), -0.009, epsilon = 1e-6);
    }

    {
        let mut rotor = machine.rotor().clone();

        let bb = rotor.bounding_box();
        assert_abs_diff_eq!(bb.xmin(), 0.0, epsilon = 1e-6);
        assert_abs_diff_eq!(bb.xmax(), 0.2, epsilon = 1e-6);
        assert_abs_diff_eq!(bb.ymin(), -0.021, epsilon = 1e-6);
        assert_abs_diff_eq!(bb.ymax(), -0.004, epsilon = 1e-6);

        rotor.set_is_stator(true);

        let bb = rotor.bounding_box();
        assert_abs_diff_eq!(bb.xmin(), 0.0, epsilon = 1e-6);
        assert_abs_diff_eq!(bb.xmax(), 0.2, epsilon = 1e-6);
        assert_abs_diff_eq!(bb.ymin(), -0.007, epsilon = 1e-6);
        assert_abs_diff_eq!(bb.ymax(), 0.01, epsilon = 1e-6);
    }

    {
        let bb = machine.bounding_box();
        assert_abs_diff_eq!(bb.xmin(), 0.0, epsilon = 1e-3);
        assert_abs_diff_eq!(bb.xmax(), 0.2, epsilon = 1e-3);
        assert_abs_diff_eq!(bb.ymin(), -0.021, epsilon = 1e-3);
        assert_abs_diff_eq!(bb.ymax(), 0.02, epsilon = 1e-3);
    }
}

#[cfg(feature = "cairo")]
#[test]
fn test_plot() {
    use cairo_viewport::*;

    let motor = create_machine();

    let view = Viewport::from_bounded_entity(&motor, SideLength::Long(500));
    let path = std::path::Path::new("tests/img/lin_machine.png");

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
