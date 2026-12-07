use std::{f64::consts::FRAC_PI_2, num::NonZeroU16, path::PathBuf, sync::Arc};

use cairo_viewport::{bounding_box::ToBoundingBox, *};
use stem_machine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    plot_lin_rotor()?;
    plot_rot_rotor()?;
    plot_lin_machine()?;
    plot_rot_machine()?;
    return Ok(());
}

fn plot_lin_rotor() -> Result<(), Box<dyn std::error::Error>> {
    let core = LinCore::new(LinCoreBuilder {
        axial_length: Length::new::<millimeter>(165.0),
        axial_coil_overhang: Length::new::<millimeter>(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: Arc::new(Material::default()),
        pole_pairs: NonZeroU16::new(5).expect("not zero"),
        air_gap: Box::new(PlainAirGap {
            num_segments: 0,
            air_gap_winding_height: Length::new::<millimeter>(0.0),
            winding_coverage: 0.0,
            starts_in_slot_middle: false,
            slots: 0,
        }),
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
        Arc::new(Material::default()),
    )
    .expect("valid magnet");
    let surface_magnet_assembly = MagnetAssembly::new(
        magnet,
        1.try_into().expect("not zero"),
        2.try_into().expect("not zero"),
    );

    let rotor =
        LinAssembly::new(core, None, Some(surface_magnet_assembly), None).expect("valid assembly");

    let rotor_zone_config =
        ZoneDrawablesConfig::new(ZoneBackgroundColor::Default, ZoneCenterConfig::None, true);

    let fp = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(&format!("docs/img/lin_rotor.svg"));

    let mut bb = rotor.bounding_box();
    bb.try_set_xmin(bb.xmin() - 0.001);
    bb.try_set_xmax(bb.xmax() + 0.001);
    bb.try_set_ymin(bb.ymin() - 0.001);
    bb.try_set_ymax(bb.ymax() + 0.001);

    let view = Viewport::from_bounding_box(&bb, SideLength::Long(800));
    view.write_to_file(&fp, |cr| {
        cr.set_source_rgb(1.0, 1.0, 1.0);
        cr.paint()?;

        for d in rotor.drawables(&rotor_zone_config, true) {
            d.draw(cr)?;
        }

        return Ok(());
    })?;

    Ok(())
}

fn plot_rot_rotor() -> Result<(), Box<dyn std::error::Error>> {
    let rotor_winding = SquirrelCageWinding::new(SquirrelCageBuilder {
        slots: NonZeroU16::new(28).expect("not zero"),
        pole_pairs: NonZeroU16::new(2).expect("not zero"),
        end_winding_leakage_coefficient: 0.35,
        wire: Arc::new(
            RectangularWire::new(
                Arc::new(Material::default()),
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

    let rotor_slot = SemiTrapezoidSlot::try_from(SemiTrapezoidWidthsAndHeightsBuilder {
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
        magnet_material: Some(Arc::new(Material::default())),
        cache: None,
    };

    let rotor_core = RotCore::new(RotCoreBuilder {
        air_gap_radius: Length::new::<millimeter>(54.4),
        yoke_radius: Length::new::<millimeter>(19.0),
        axial_length: Length::new::<millimeter>(165.0),
        axial_coil_overhang: Length::new::<millimeter>(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: Arc::new(Material::default()),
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

    let rotor_zone_config = ZoneDrawablesConfig::new(
        ZoneBackgroundColor::Phase,
        ZoneCenterConfig::Arrow(ZoneArrowConfig::new(false, 0.8, None)),
        true,
    );

    let fp = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(&format!("docs/img/rot_rotor.svg"));

    let mut bb = rotor.bounding_box();
    bb.try_set_xmin(bb.xmin() - 0.001);
    bb.try_set_xmax(bb.xmax() + 0.001);
    bb.try_set_ymin(bb.ymin() - 0.001);
    bb.try_set_ymax(bb.ymax() + 0.001);

    let view = Viewport::from_bounding_box(&bb, SideLength::Long(800));
    view.write_to_file(&fp, |cr| {
        cr.set_source_rgb(1.0, 1.0, 1.0);
        cr.paint()?;

        for d in rotor.drawables(&rotor_zone_config, true) {
            d.draw(cr)?;
        }

        return Ok(());
    })?;

    Ok(())
}

fn plot_lin_machine() -> Result<(), Box<dyn std::error::Error>> {
    let winding = ToothCoilWinding::new(ToothCoilMinimalBuilder {
        slots: NonZeroU16::new(12).expect("not zero"),
        pole_pairs: NonZeroU16::new(5).expect("not zero"),
        phases: NonZeroU16::new(3).expect("not zero"),
        layers: NonZeroU16::new(2).expect("not zero"),
        winding_table_constructor: WindingTableConstructor::Tingley,
    })?;

    let slot = RectangularSlot::new(
        Length::new::<millimeter>(10.0),
        Length::new::<millimeter>(2.0),
        Length::new::<millimeter>(12.0),
        Length::new::<millimeter>(1.0),
        true,
    )?;

    let core = LinCore::new(LinCoreBuilder {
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
            Arc::new(slot),
        )),
        flux_barrier: None,
        height: Length::new::<millimeter>(20.0),
        width: Length::new::<millimeter>(200.0),
    })?;

    let sleeve = SleeveParams::new(
        Arc::new(Material::default()),
        Length::new::<millimeter>(2.0),
    )?;

    let stator = LinAssembly::new(core, Some(Arc::new(winding)), None, Some(sleeve))?;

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
    })?;

    let magnet = BlockMagnet::new(
        Length::new::<millimeter>(20.0),
        Length::new::<millimeter>(8.0),
        Length::new::<millimeter>(5.0),
        Length::new::<millimeter>(0.0),
        Arc::new(Material::default()),
    )?;

    let surface_magnet_assembly = MagnetAssembly::new(
        magnet,
        1.try_into().expect("not zero"),
        2.try_into().expect("not zero"),
    );

    let sleeve = SleeveParams::new(
        Arc::new(Material::default()),
        Length::new::<millimeter>(2.0),
    )?;

    let rotor = LinAssembly::new(core, None, Some(surface_magnet_assembly), Some(sleeve))?;

    let machine = LinMachine::new(
        "Linear machine".into(),
        stator,
        rotor,
        Length::new::<millimeter>(2.0),
    )?;

    let zone_config = ZoneDrawablesConfig::new(
        ZoneBackgroundColor::Phase,
        ZoneCenterConfig::Arrow(ZoneArrowConfig::new(false, 0.8, None)),
        true,
    );

    let fp = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(&format!("docs/img/lin_machine.svg"));

    let mut bb = machine.bounding_box();
    bb.try_set_xmin(bb.xmin() - 0.001);
    bb.try_set_xmax(bb.xmax() + 0.001);
    bb.try_set_ymin(bb.ymin() - 0.001);
    bb.try_set_ymax(bb.ymax() + 0.001);

    let view = Viewport::from_bounding_box(&bb, SideLength::Long(800));
    view.write_to_file(&fp, |cr| {
        cr.set_source_rgb(1.0, 1.0, 1.0);
        cr.paint()?;

        for d in machine.stator().drawables(&zone_config, true) {
            d.draw(cr)?;
        }

        for d in machine.rotor().drawables(&zone_config, true) {
            d.draw(cr)?;
        }

        return Ok(());
    })?;

    Ok(())
}

fn plot_rot_machine() -> Result<(), Box<dyn std::error::Error>> {
    let stator_winding = DistributedWinding::new(DistributedMinimalBuilder {
        slots: NonZeroU16::new(36).expect("not zero"),
        pole_pairs: NonZeroU16::new(2).expect("not zero"),
        phases: NonZeroU16::new(3).expect("not zero"),
        layers: NonZeroU16::new(1).expect("not zero"),
        winding_table_constructor: WindingTableConstructor::Tingley,
        coil_throw_reduction: 0,
        zone_shift: 0,
    })?;

    let stator_slot = SemiTrapezoidSlot::try_from(SemiTrapezoidWithoutSlopesBuilder {
        opening_width: Length::new::<millimeter>(2.0),
        opening_height: Length::new::<millimeter>(0.75),
        consider_tooth_tip_leakage: true,
        top_radius: Length::new::<millimeter>(1.0),
        opening_radius: Length::new::<millimeter>(0.0),
        bottom_radius: Length::new::<millimeter>(0.5),
        bottom_width: Length::new::<millimeter>(9.21),
        height: Length::new::<millimeter>(17.75),
        slot_angle: 10.0 / 180.0 * std::f64::consts::PI,
    })?;

    let stator_core = RotCore::new(RotCoreBuilder {
        air_gap_radius: Length::new::<millimeter>(55.0),
        yoke_radius: Length::new::<millimeter>(85.0),
        axial_length: Length::new::<millimeter>(165.0),
        axial_coil_overhang: Length::new::<millimeter>(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: Arc::new(Material::default()),
        pole_pairs: NonZeroU16::new(2).expect("not zero"),
        air_gap: Box::new(SlottedAirGap::new(
            NonZeroU16::new(36).expect("not zero"),
            false,
            CarterFactorModel::Bin12,
            Arc::new(stator_slot),
        )),
        flux_barrier: None,
    })?;

    let stator = RotAssembly::new(stator_core, Some(Arc::new(stator_winding)), None, None)?;

    let rotor_winding = SquirrelCageWinding::new(SquirrelCageBuilder {
        slots: NonZeroU16::new(28).expect("not zero"),
        pole_pairs: NonZeroU16::new(2).expect("not zero"),
        end_winding_leakage_coefficient: 0.35,
        wire: Arc::new(RectangularWire::new(
            Arc::new(Material::default()),
            Length::new::<millimeter>(5.5),
            Length::new::<millimeter>(6.7),
            Length::new::<millimeter>(0.0),
        )?),
        end_ring_width: Length::new::<millimeter>(11.0),
        end_ring_height: Length::new::<millimeter>(11.2),
        consider_current_displacement: true,
    })?;

    let rotor_slot = SemiTrapezoidSlot::try_from(SemiTrapezoidWidthsAndHeightsBuilder {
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
    })?;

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
        magnet_material: Some(Arc::new(Material::default())),
        cache: None,
    };

    let rotor_core = RotCore::new(RotCoreBuilder {
        air_gap_radius: Length::new::<millimeter>(54.4),
        yoke_radius: Length::new::<millimeter>(19.0),
        axial_length: Length::new::<millimeter>(165.0),
        axial_coil_overhang: Length::new::<millimeter>(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: Arc::new(Material::default()),
        pole_pairs: NonZeroU16::new(2).expect("not zero"),
        air_gap: Box::new(SlottedAirGap::new(
            NonZeroU16::new(28).expect("not zero"),
            false,
            CarterFactorModel::Bin12,
            Arc::new(rotor_slot),
        )),
        flux_barrier: Some(Box::new(flux_barrier)),
    })?;

    let rotor = RotAssembly::new(rotor_core, Some(Arc::new(rotor_winding)), None, None)?;

    let machine = RotMachine::new("FLS-364-V1".into(), stator, rotor)?;

    let stator_zone_config = ZoneDrawablesConfig::new(
        ZoneBackgroundColor::Phase,
        ZoneCenterConfig::Arrow(ZoneArrowConfig::new(false, 0.8, None)),
        true,
    );

    let rotor_zone_config =
        ZoneDrawablesConfig::new(ZoneBackgroundColor::Default, ZoneCenterConfig::None, true);

    let fp = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(&format!("docs/img/rot_machine.svg"));

    let mut bb = machine.bounding_box();
    bb.try_set_xmin(bb.xmin() - 0.001);
    bb.try_set_xmax(bb.xmax() + 0.001);
    bb.try_set_ymin(bb.ymin() - 0.001);
    bb.try_set_ymax(bb.ymax() + 0.001);

    let view = Viewport::from_bounding_box(&bb, SideLength::Long(800));
    view.write_to_file(&fp, |cr| {
        cr.set_source_rgb(1.0, 1.0, 1.0);
        cr.paint()?;

        for d in machine.stator().drawables(&stator_zone_config, true) {
            d.draw(cr)?;
        }

        for d in machine.rotor().drawables(&rotor_zone_config, true) {
            d.draw(cr)?;
        }

        return Ok(());
    })?;

    Ok(())
}
