use std::{f64::consts::PI, num::NonZeroUsize, sync::Arc};

#[cfg(feature = "caching")]
use std::num::NonZeroU16;

use approxim::assert_abs_diff_eq;

use stem_machine::prelude::*;

fn plain_core_with_surface_magnets(covered_angle: f64, tangential: NonZeroUsize) -> RotAssembly {
    /// Core of the spindle motor used in the star point switch paper
    fn core() -> RotCore {
        return RotCoreBuilder {
            air_gap_radius: Length::new::<millimeter>(4.0),
            yoke_radius: Length::new::<millimeter>(0.05),
            axial_length: Length::new::<millimeter>(48.0),
            axial_coil_overhang: Length::new::<millimeter>(0.0),
            iron_fill_factor: 0.92,
            material: Arc::new(Material::default()),
            pole_pairs: 1.try_into().unwrap(),
            skew_angle: 20.0 * PI / 180.0,
            air_gap: Box::new(PlainAirGap {
                air_gap_winding_height: Length::new::<millimeter>(0.0),
                num_segments: 0,
                winding_coverage: 0.0,
                starts_in_slot_middle: true,
                slots: 0,
            }),
            flux_barrier: None,
        }
        .try_into()
        .unwrap();
    }

    fn magnet(covered_angle: f64, tangential: NonZeroUsize) -> MagnetAssembly {
        let magnet = ArcParallelMagnet::with_const_thickness(
            Length::new::<millimeter>(48.0),
            Length::new::<millimeter>(4.0),
            SideHeightOrThickness::Thickness(Length::new::<millimeter>(0.5)),
            AngleOrWidth::Angle(covered_angle * PI / 180.0),
            Arc::new(Material::default()),
        )
        .unwrap();
        return MagnetAssembly::new(magnet, NonZeroUsize::MIN, tangential);
    }

    return RotAssembly::new(core(), None, Some(magnet(covered_angle, tangential)), None).unwrap();
}

#[cfg(feature = "caching")]
fn create_slotted_core() -> RotCore {
    let slot: SemiTrapezoidSlot = SemiTrapezoidWithoutSlopesBuilder {
        bottom_width: Length::new::<millimeter>(9.21),
        opening_width: Length::new::<millimeter>(2.0),
        height: Length::new::<millimeter>(17.75),
        opening_height: Length::new::<millimeter>(2.0),
        slot_angle: PI / 18.0,
        bottom_radius: Length::new::<millimeter>(2.0),
        top_radius: Length::new::<millimeter>(2.0),
        opening_radius: Length::new::<millimeter>(0.5),
        consider_tooth_tip_leakage: false,
    }
    .try_into()
    .unwrap();

    RotCoreBuilder {
        air_gap_radius: Length::new::<millimeter>(55.0),
        yoke_radius: Length::new::<millimeter>(85.0),
        axial_length: Length::new::<millimeter>(165.0),
        axial_coil_overhang: Length::new::<millimeter>(0.0),
        iron_fill_factor: 1.0,
        material: Arc::new(Material::default()),
        pole_pairs: 2.try_into().expect("not zero"),
        skew_angle: 0.0,
        air_gap: Box::new(SlottedAirGap::new(
            36.try_into().expect("not zero"),
            false,
            CarterFactorModel::Bin12,
            Arc::new(slot.clone()),
        )),
        flux_barrier: None,
    }
    .try_into()
    .expect("valid magnetic core")
}

#[cfg(feature = "caching")]
fn create_distributed_winding() -> DistributedWinding {
    let mut material = Material::default();
    material.set_mass_density(MassDensity::new::<kilogram_per_cubic_meter>(8920.0).into());
    material.set_electrical_resistivity(ElectricalResistivity::new::<ohm_meter>(1.68e-8).into());
    let copper = Arc::new(material);

    let wire_1 = RoundWire::new(
        copper.clone(),
        Length::new::<millimeter>(0.67),
        Length::new::<millimeter>(0.0),
        Length::new::<millimeter>(0.1),
    )
    .unwrap();
    let wire_2 = RoundWire::new(
        copper.clone(),
        Length::new::<millimeter>(0.71),
        Length::new::<millimeter>(0.0),
        Length::new::<millimeter>(0.1),
    )
    .unwrap();

    let strand_list = vec![
        WireGroup::new(Arc::new(wire_1), 2.try_into().unwrap()),
        WireGroup::new(Arc::new(wire_2), 3.try_into().unwrap()),
    ];
    let wire = StrandedWire::new(strand_list).unwrap();

    DistributedBuilder {
        slots: 36.try_into().expect("not zero"),
        pole_pairs: 2.try_into().expect("not zero"),
        phases: 3.try_into().expect("not zero"),
        layers: 2.try_into().expect("not zero"),
        coil_throw_reduction: 0,
        zone_shift: 0,
        winding_table_constructor: WindingTableConstructor::Tingley,
        turns_per_coil: 15.try_into().expect("not zero"),
        parallel_paths: 1.try_into().expect("not zero"),
        connection: Connection::Star,
        end_winding_leakage_coefficient: 0.25,
        wire: Arc::new(wire),
        concentric_coils: false,
        end_winding_half_turn_length_override: None,
    }
    .try_into()
    .unwrap()
}

#[cfg(feature = "caching")]
fn slotted_core_with_symmetric_winding() -> RotAssembly {
    RotAssembly::new(
        create_slotted_core().into(),
        Some(Arc::new(create_distributed_winding())),
        None,
        None,
    )
    .unwrap()
}

#[cfg(feature = "caching")]
fn slotted_core_with_asymmetric_winding() -> RotAssembly {
    let winding = create_distributed_winding();
    let mut coil_assembly = CoilAssembly::from(&winding);

    // Delete both of the coils in slot 0 and one coils in slot 1
    coil_assembly.remove(Zone::new(0, 0)).unwrap();
    coil_assembly.remove(Zone::new(0, 1)).unwrap();
    coil_assembly.remove(Zone::new(1, 1)).unwrap();

    RotAssembly::new(
        create_slotted_core().into(),
        Some(Arc::new(coil_assembly)),
        None,
        None,
    )
    .unwrap()
}

#[test]
fn test_pole_coverage_() {
    {
        let assembly = plain_core_with_surface_magnets(180.0, 1.try_into().unwrap());
        assert_abs_diff_eq!(assembly.pole_coverage(), 1.0);
    }

    {
        let assembly = plain_core_with_surface_magnets(90.0, 1.try_into().unwrap());
        assert_abs_diff_eq!(assembly.pole_coverage(), 0.5);
    }

    {
        let assembly = plain_core_with_surface_magnets(18.0, 1.try_into().unwrap());
        assert_abs_diff_eq!(assembly.pole_coverage(), 0.1);
    }

    {
        let assembly = plain_core_with_surface_magnets(90.0, 2.try_into().unwrap());
        assert_abs_diff_eq!(assembly.pole_coverage(), 1.0);
    }

    {
        let assembly = plain_core_with_surface_magnets(45.0, 2.try_into().unwrap());
        assert_abs_diff_eq!(assembly.pole_coverage(), 0.5);
    }
}

#[cfg(feature = "caching")]
#[test]
fn test_winding_properties_asymmetric_winding() {
    let mut assembly = slotted_core_with_asymmetric_winding();

    for enable in [false, true] {
        assembly.set_caching(enable);
        assert_eq!(assembly.slot_fill_factor_conductor_at(0).unwrap(), 0.0);
        assert_eq!(assembly.slot_fill_factor_overall_at(0).unwrap(), 0.0);
        assert_abs_diff_eq!(
            assembly.slot_fill_factor_conductor_at(1).unwrap(),
            0.23,
            epsilon = 1e-3
        );
        assert_abs_diff_eq!(
            assembly.slot_fill_factor_overall_at(1).unwrap(),
            0.382,
            epsilon = 1e-3
        );
        assert_abs_diff_eq!(
            assembly.slot_fill_factor_conductor_at(2).unwrap(),
            0.473,
            epsilon = 1e-3
        );
        assert_abs_diff_eq!(
            assembly.slot_fill_factor_overall_at(2).unwrap(),
            0.786,
            epsilon = 1e-3
        );

        assert_abs_diff_eq!(
            assembly.winding_mass().eval(&[]).get::<kilogram>(),
            4.8703,
            epsilon = 1e-3
        );
    }
}

#[cfg(feature = "caching")]
#[test]
fn test_compare_resistances_and_inductances() {
    let air_gap = Length::new::<millimeter>(0.8);
    let mut assembly = slotted_core_with_symmetric_winding();
    assembly.set_effective_air_gap(air_gap).expect("not zero");

    for enable in [false, true] {
        assembly.set_caching(enable);

        let wdg = assembly.winding().unwrap();
        let core = assembly.core();

        assert_abs_diff_eq!(
            assembly
                .slot_leakage_inductance(NonZeroU16::MIN, SpatialOrder::Electrical(1))
                .eval(&[])
                .get::<microhenry>(),
            wdg.slot_leakage_inductance(
                core.as_core_ref(),
                NonZeroU16::MIN,
                SpatialOrder::Electrical(1),
                air_gap
            )
            .eval(&[])
            .get::<microhenry>(),
            epsilon = 1e-3
        );
        assert_abs_diff_eq!(
            assembly
                .end_winding_leakage_inductance(NonZeroU16::MIN, SpatialOrder::Electrical(1))
                .eval(&[])
                .get::<microhenry>(),
            wdg.end_winding_leakage_inductance(
                core.as_core_ref(),
                NonZeroU16::MIN,
                SpatialOrder::Electrical(1),
                air_gap
            )
            .eval(&[])
            .get::<microhenry>(),
            epsilon = 1e-3
        );
        assert_abs_diff_eq!(
            assembly
                .air_gap_leakage_inductance(NonZeroU16::MIN, SpatialOrder::Electrical(1))
                .eval(&[])
                .get::<microhenry>(),
            wdg.air_gap_leakage_inductance(
                core.as_core_ref(),
                NonZeroU16::MIN,
                SpatialOrder::Electrical(1),
                air_gap
            )
            .eval(&[])
            .get::<microhenry>(),
            epsilon = 1e-3
        );
        assert_abs_diff_eq!(
            assembly
                .main_inductance(NonZeroU16::MIN, SpatialOrder::Electrical(1))
                .eval(&[])
                .get::<microhenry>(),
            wdg.main_inductance(
                core.as_core_ref(),
                NonZeroU16::MIN,
                SpatialOrder::Electrical(1),
                air_gap
            )
            .eval(&[])
            .get::<microhenry>(),
            epsilon = 1e-3
        );
        assert_abs_diff_eq!(
            assembly
                .air_gap_inductance(NonZeroU16::MIN, SpatialOrder::Electrical(1))
                .eval(&[])
                .get::<microhenry>(),
            wdg.air_gap_inductance(
                core.as_core_ref(),
                NonZeroU16::MIN,
                SpatialOrder::Electrical(1),
                air_gap
            )
            .eval(&[])
            .get::<microhenry>(),
            epsilon = 1e-3
        );
        assert_abs_diff_eq!(
            assembly
                .leakage_inductance(NonZeroU16::MIN, SpatialOrder::Electrical(1))
                .eval(&[])
                .get::<microhenry>(),
            wdg.leakage_inductance(
                core.as_core_ref(),
                NonZeroU16::MIN,
                SpatialOrder::Electrical(1),
                air_gap
            )
            .eval(&[])
            .get::<microhenry>(),
            epsilon = 1e-3
        );
        assert_abs_diff_eq!(
            assembly
                .inductance(NonZeroU16::MIN, SpatialOrder::Electrical(1))
                .eval(&[])
                .get::<microhenry>(),
            wdg.inductance(
                core.as_core_ref(),
                NonZeroU16::MIN,
                SpatialOrder::Electrical(1),
                air_gap
            )
            .eval(&[])
            .get::<microhenry>(),
            epsilon = 1e-3
        );
        assert_abs_diff_eq!(
            assembly.resistance(NonZeroU16::MIN).eval(&[]).get::<ohm>(),
            wdg.resistance(core.as_core_ref(), NonZeroU16::MIN)
                .eval(&[])
                .get::<ohm>(),
            epsilon = 1e-3
        );
    }
}
