use std::{
    f64::consts::{FRAC_PI_2, PI},
    num::NonZeroU16,
    sync::Arc,
};

use approxim::assert_abs_diff_eq;
use stem_machine::prelude::*;

fn create_fls_364_v1() -> RotMachine {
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
    let wire = StrandedWire::new(vec![
        WireGroup {
            wire: Arc::new(
                RoundWire::new(
                    mat.clone(),
                    Length::new::<millimeter>(0.67),
                    Length::new::<millimeter>(0.0),
                    Length::new::<millimeter>(0.05025),
                )
                .expect("valid wire"),
            ),
            number_wires: 2.try_into().expect("not zero"),
        },
        WireGroup {
            wire: Arc::new(
                RoundWire::new(
                    mat.clone(),
                    Length::new::<millimeter>(0.71),
                    Length::new::<millimeter>(0.0),
                    Length::new::<millimeter>(0.05325),
                )
                .expect("valid wire"),
            ),
            number_wires: 3.try_into().expect("not zero"),
        },
    ])
    .expect("valid wire");

    let stator_winding = DistributedWinding::new(DistributedBuilder {
        slots: NonZeroU16::new(36).expect("not zero"),
        pole_pairs: NonZeroU16::new(2).expect("not zero"),
        phases: NonZeroU16::new(3).expect("not zero"),
        layers: NonZeroU16::new(1).expect("not zero"),
        winding_table_constructor: WindingTableConstructor::Tingley,
        turns_per_coil: 30.try_into().expect("not zero"),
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
        opening_width: Length::new::<millimeter>(2.0),
        opening_height: Length::new::<millimeter>(0.75),
        consider_tooth_tip_leakage: true,
        top_radius: Length::new::<millimeter>(1.0),
        opening_radius: Length::new::<millimeter>(0.0),
        bottom_radius: Length::new::<millimeter>(0.5),
        bottom_width: Length::new::<millimeter>(9.21),
        height: Length::new::<millimeter>(17.75),
        slot_angle: 10.0 / 180.0 * PI,
    })
    .expect("valid slot");

    let stator_core = RotCore::new(RotCoreBuilder {
        air_gap_radius: Length::new::<millimeter>(55.0),
        yoke_radius: Length::new::<millimeter>(85.0),
        axial_length: Length::new::<millimeter>(165.0),
        axial_coil_overhang: Length::new::<millimeter>(0.0),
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

    let rotor_winding = SquirrelCageWinding::new(SquirrelCageBuilder {
        slots: NonZeroU16::new(28).expect("not zero"),
        pole_pairs: NonZeroU16::new(2).expect("not zero"),
        end_winding_leakage_coefficient: 0.35,
        wire: Arc::new(
            RectangularWire::new(
                mat,
                Length::new::<millimeter>(5.5),
                Length::new::<millimeter>(6.7),
                Length::new::<millimeter>(0.0),
            )
            .expect("valid wire"),
        ),
        end_ring_width: Length::new::<millimeter>(11.0),
        end_ring_height: Length::new::<millimeter>(11.2),
        consider_current_displacement: true,
    })
    .expect("valid winding");

    let rotor_slot = SemiTrapezoidSlot::try_from(SemiTrapezoidAnglesTopSideWidthBuilder {
        opening_width: Length::new::<millimeter>(1.5),
        opening_height: Length::new::<millimeter>(0.75),
        consider_tooth_tip_leakage: true,
        top_radius: Length::new::<millimeter>(0.0),
        opening_radius: Length::new::<millimeter>(0.0),
        bottom_radius: Length::new::<millimeter>(0.0),
        bottom_width: Length::new::<millimeter>(6.76),
        height: Length::new::<millimeter>(6.79),
        slot_angle: 10.0 / 180.0 * PI,
        top_width: Length::new::<millimeter>(1.5),
        bottom_angle: BottomAngle::FromWidthAndHeight {
            bottom_width: Length::new::<millimeter>(6.76),
            bottom_side_width: Length::new::<millimeter>(6.76),
            bottom_height: Length::new::<millimeter>(0.0),
            slot_angle: -PI / 14.0,
        },
        top_angle: TopAngle::FromWidthAndHeight {
            top_width: Length::new::<millimeter>(1.5),
            top_side_width: Length::new::<millimeter>(8.0),
            top_height: Length::new::<millimeter>(0.5),
            slot_angle: -PI / 14.0,
        },
        bottom_side_radius: Length::new::<millimeter>(0.0),
        top_side_radius: Length::new::<millimeter>(0.0),
        top_side_width: Length::new::<millimeter>(8.0),
    })
    .expect("valid slot");

    let flux_barrier = V1rFluxBarrier {
        yoke_distance: Length::new::<millimeter>(4.5),
        relief_path_air_gap_width: Length::new::<millimeter>(3.5),
        relief_path_length: Length::new::<millimeter>(1.33),
        relief_path_width: Length::new::<millimeter>(4.0),
        opening_angle: FRAC_PI_2,
        magnet_space_width: Length::new::<millimeter>(10.0),
        magnet_space_height: Length::new::<millimeter>(20.0),
        glue_gap: Length::new::<millimeter>(0.2),
        leakage_path_width: Length::new::<millimeter>(1.0),
        magnet_material: Some(Arc::new(magnet_material)),
        cache: None,
    };

    let rotor_core = RotCore::new(RotCoreBuilder {
        air_gap_radius: Length::new::<millimeter>(54.4),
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
        flux_barrier: Some(Box::new(flux_barrier)),
    })
    .expect("valid core");

    let rotor = RotAssembly::new(rotor_core, Some(Arc::new(rotor_winding)), None, None)
        .expect("valid assembly");

    RotMachine::new("MEAS-Servo".into(), stator, rotor).expect("valid machine")
}

#[test]
fn test_mass_and_inertia() {
    let motor = create_fls_364_v1();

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
        25.597,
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
    assert!(compare_or_create(path, &callback, 0.99).is_ok());
}
