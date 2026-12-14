use std::{f64::consts::FRAC_PI_2, num::NonZeroU16, sync::Arc};

use stem_machine::prelude::*;

fn material(density: f64) -> Material {
    let mut material = Material::default();
    let density = MassDensity::new::<kilogram_per_cubic_meter>(density);
    material.set_mass_density(density.into());
    material
}

/// Build the stator and rotor of the FLS-364 V1 using the same core steel
/// and conductor material for both assemblies.
pub fn build() -> (RotAssembly, RotAssembly) {
    let mut copper = material(8920.0);

    // Resistivity at 20 °C, temperature coefficient in 1/K and reference
    // temperature in K.
    let resistivity = unary::FirstOrderTaylor::new(
        DynQuantity::new(1e-6 / 56.0, PredefUnit::ElectricalResistivity),
        DynQuantity::new(0.00393, PredefUnit::None)
            / DynQuantity::new(1.0, PredefUnit::Temperature),
        DynQuantity::new(293.15, PredefUnit::Temperature),
    )
    .expect("valid resistivity");
    let resistivity = VarQuantity::new(resistivity).expect("valid quantity");
    copper.set_electrical_resistivity(resistivity);
    let copper = Arc::new(copper);
    let steel = Arc::new(material(7650.0));

    let stator = stator(steel.clone(), copper.clone());
    let rotor = rotor(steel, copper);
    (stator, rotor)
}

fn stator(steel: Arc<Material>, copper: Arc<Material>) -> RotAssembly {
    let pole_pairs = NonZeroU16::new(2).expect("not zero");
    let slots = NonZeroU16::new(36).expect("not zero");

    // Each turn consists of five parallel strands of two different diameters.
    let group = |diameter, insulation, count: usize| WireGroup {
        wire: Arc::new(
            RoundWire::new(
                copper.clone(),
                Length::new::<millimeter>(diameter),
                Length::new::<millimeter>(0.0),
                Length::new::<millimeter>(insulation),
            )
            .expect("valid wire"),
        ),
        num_wires: count.try_into().expect("not zero"),
    };
    let groups = vec![group(0.67, 0.05025, 2), group(0.71, 0.05325, 3)];
    let wire = StrandedWire::new(groups).expect("valid stranded wire");
    let winding = DistributedWinding::new(DistributedBuilder {
        slots,
        pole_pairs,
        phases: NonZeroU16::new(3).expect("not zero"),
        layers: NonZeroU16::MIN,
        winding_table_constructor: WindingTableConstructor::Tingley,
        turns_per_coil: 30.try_into().expect("not zero"),
        parallel_paths: NonZeroU16::MIN,
        connection: Connection::Star,
        end_winding_leakage_coefficient: 0.25,
        wire: Arc::new(wire),
        end_winding_half_turn_length_override: None,
        coil_throw_reduction: 0,
        zone_shift: 0,
        concentric_coils: false,
    })
    .expect("valid winding");

    let slot: SemiTrapezoidSlot = SemiTrapezoidWithoutSlopesBuilder {
        opening_width: Length::new::<millimeter>(2.0),
        opening_height: Length::new::<millimeter>(0.75),
        consider_tooth_tip_leakage: true,
        top_radius: Length::new::<millimeter>(1.0),
        opening_radius: Length::new::<millimeter>(0.0),
        bottom_radius: Length::new::<millimeter>(0.5),
        bottom_width: Length::new::<millimeter>(9.21),
        height: Length::new::<millimeter>(17.75),
        slot_angle: 10.0_f64.to_radians(),
    }
    .try_into()
    .expect("valid stator slot");
    let core = RotCore::new(RotCoreBuilder {
        air_gap_radius: Length::new::<millimeter>(55.0),
        yoke_radius: Length::new::<millimeter>(85.0),
        axial_length: Length::new::<millimeter>(165.0),
        axial_coil_overhang: Length::new::<millimeter>(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: steel,
        pole_pairs,
        air_gap: Box::new(SlottedAirGap::new(
            slots,
            false,
            CarterFactorModel::Bin12,
            Arc::new(slot),
        )),
        flux_barrier: None,
    })
    .expect("valid stator core");
    let assembly = RotAssembly::new(core, Some(Arc::new(winding)), None, None);
    assembly.expect("valid stator")
}

fn rotor(steel: Arc<Material>, copper: Arc<Material>) -> RotAssembly {
    let pole_pairs = NonZeroU16::new(2).expect("not zero");
    let slots = NonZeroU16::new(28).expect("not zero");
    let bar = RectangularWire::new(
        copper,
        Length::new::<millimeter>(5.5),
        Length::new::<millimeter>(6.7),
        Length::new::<millimeter>(0.0),
    )
    .expect("valid rotor bar");
    let winding = SquirrelCageWinding::new(SquirrelCageBuilder {
        slots,
        pole_pairs,
        end_winding_leakage_coefficient: 0.35,
        wire: Arc::new(bar),
        end_ring_width: Length::new::<millimeter>(11.0),
        end_ring_height: Length::new::<millimeter>(11.2),
        consider_current_displacement: true,
    })
    .expect("valid cage winding");

    let slot: SemiTrapezoidSlot = SemiTrapezoidWidthsAndHeightsBuilder {
        opening_width: Length::new::<millimeter>(1.5),
        opening_height: Length::new::<millimeter>(0.75),
        consider_tooth_tip_leakage: true,
        top_radius: Length::new::<millimeter>(0.0),
        opening_radius: Length::new::<millimeter>(0.0),
        bottom_radius: Length::new::<millimeter>(0.0),
        bottom_width: Length::new::<millimeter>(6.76),
        top_width: Length::new::<millimeter>(1.5),
        bottom_side_radius: Length::new::<millimeter>(0.0),
        top_side_radius: Length::new::<millimeter>(0.0),
        top_side_width: Length::new::<millimeter>(8.0),
        bottom_side_width: Length::new::<millimeter>(6.76),
        bottom_height: Length::new::<millimeter>(0.0),
        side_height: Length::new::<millimeter>(5.54),
        top_height: Length::new::<millimeter>(0.5),
    }
    .try_into()
    .expect("valid rotor slot");

    let magnet = material(4950.0);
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
        magnet_material: Some(Arc::new(magnet)),
        cache: None,
    };
    let core = RotCore::new(RotCoreBuilder {
        air_gap_radius: Length::new::<millimeter>(54.4),
        yoke_radius: Length::new::<millimeter>(19.0),
        axial_length: Length::new::<millimeter>(165.0),
        axial_coil_overhang: Length::new::<millimeter>(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: steel,
        pole_pairs,
        air_gap: Box::new(SlottedAirGap::new(
            slots,
            false,
            CarterFactorModel::Bin12,
            Arc::new(slot),
        )),
        flux_barrier: Some(Box::new(flux_barrier)),
    })
    .expect("valid rotor core");
    let assembly = RotAssembly::new(core, Some(Arc::new(winding)), None, None);
    assembly.expect("valid rotor")
}
