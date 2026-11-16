use std::num::NonZeroU16;

use compare_variables::Comparison;
use stem_core::planar_geo::prelude::*;
use stem_winding::prelude::*;

use crate::assembly::{LinAssembly, RotAssembly, Sleeve};

pub type ElectricCurrentLoading = uom::si::Quantity<
    uom::si::ISQ<
        uom::typenum::N1,
        uom::typenum::Z0,
        uom::typenum::Z0,
        uom::typenum::P1,
        uom::typenum::Z0,
        uom::typenum::Z0,
        uom::typenum::Z0,
    >,
    uom::si::SI<f64>,
    f64,
>;

pub trait AssemblyExt: crate::private::Sealed {
    fn core<'core>(&'core self) -> CoreRef<'core>;

    fn winding(&self) -> Option<&dyn Winding>;

    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly>;

    /**
    Return a reference to the sleeve, if the component has one.
     */
    fn sleeve<'a>(&'a self) -> Option<Sleeve<'a>>;

    fn effective_air_gap(&self) -> Length;

    fn core_air_gap(&self) -> Length;

    fn pole_coverage(&self) -> f64;

    fn core_mass(&self) -> &VarQuantity<Mass>;

    fn wire_mass(&self) -> &VarQuantity<Mass>;

    fn surface_magnets_mass(&self) -> &VarQuantity<Mass>;

    fn interior_magnets_mass(&self) -> &VarQuantity<Mass>;

    fn is_symmetric(&self) -> bool;

    fn pole_pairs(&self) -> NonZeroU16;

    fn slots(&self) -> u16;

    fn phases(&self) -> u16;

    fn num_surface_magnets(&self) -> usize;

    fn flux_linkage_per_air_gap_flux_density(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> Area;

    fn current_to_electric_loading_conversion_factor(&self, phase: NonZeroU16) -> ReciprocalLength;

    fn slot_opening_factor(&self, spatial_order: SpatialOrder) -> f64;

    fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64;

    fn resistance(&self, phase: NonZeroU16) -> VarQuantity<ElectricalResistance>;

    fn main_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance>;

    fn air_gap_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance>;

    fn end_winding_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance>;

    fn slot_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance>;

    // =========================================================================

    fn sleeve_mass(&self) -> VarQuantity<Mass> {
        self.sleeve().map(|s| s.mass()).unwrap_or_default()
    }

    fn mass(&self) -> VarQuantity<Mass> {
        self.core_mass().clone()
            + self.wire_mass()
            + self.sleeve_mass()
            + self.surface_magnets_mass()
            + self.interior_magnets_mass()
    }

    fn surface_magnets(&self, split: bool) -> Magnets {
        match self.surface_magnet_assembly() {
            Some(ma) => self.core().surface_magnets(ma, split),
            None => Magnets::from_iter([].into_iter()),
        }
    }

    fn interior_magnets(&self, split: bool) -> Magnets {
        self.core().interior_magnets(split)
    }

    fn wire_volume(&self) -> Volume {
        self.winding()
            .map(|w| {
                w.coil_properties_iter(self.core())
                    .map(|cp| cp.volume())
                    .sum()
            })
            .unwrap_or_default()
    }

    fn winding_zones(&self) -> WindingZones {
        let coil_layout = self
            .winding()
            .map(|w| w.coil_layout())
            .unwrap_or(CoilLayout::Single);
        self.core().winding_zones(&coil_layout)
    }

    #[cfg(feature = "cairo")]
    fn zone_drawables<'a>(
        &'a self,
        zone_config: &'a ZoneDrawablesConfig,
    ) -> Option<stem_winding::draw::WindingZoneDrawables<'a>> {
        self.winding()
            .map(|wdg| wdg.zone_drawables(self.core(), zone_config))
    }

    fn sleeve_shape(&self) -> Option<Shape> {
        return self.sleeve().map(|sleeve| sleeve.shape());
    }

    #[cfg(feature = "cairo")]
    fn sleeve_drawable(&self) -> Option<Drawable> {
        return self.sleeve().map(|sleeve| sleeve.drawable());
    }

    // fn shapes(&self) -> Vec<Shape> {
    //     let (core_shape, (mut zone_shapes, mut magnet_shapes)) = rayon::join(
    //         || self.core_shape(),
    //         || {
    //             rayon::join(
    //                 || self.zone_shapes(zone_config),
    //                 || self.magnet_shapes(split_magnets),
    //             )
    //         },
    //     );

    //     let mut shapes = vec![self.core_shape()];
    //     shapes.append(&mut zone_shapes);
    //     shapes.append(&mut magnet_shapes);
    //     if let Some(sleeve_shape) = self.sleeve_shape() {
    //         shapes.push(sleeve_shape);
    //     }

    //     return shapes;
    // }

    // #[cfg(feature = "cairo")]
    // fn drawables(
    //     &self,
    //     zone_config: &ZoneDrawablesConfig,
    //     split_magnets: bool,
    // ) -> Vec<DrawableShape> {
    //     let (core_drawable, (mut zone_drawables, mut magnet_drawables)) =
    // rayon::join(         || self.core_drawable(),
    //         || {
    //             rayon::join(
    //                 || self.zone_drawables(zone_config),
    //                 || self.magnet_drawables(split_magnets),
    //             )
    //         },
    //     );

    //     let mut drawables = vec![core_drawable];
    //     drawables.append(&mut zone_drawables);
    //     drawables.append(&mut magnet_drawables);
    //     if let Some(sleeve_drawable) = self.sleeve_drawable() {
    //         drawables.push(sleeve_drawable);
    //     }

    //     return drawables;
    // }

    fn slot_fill_factor_conductor_at(&self, slot: u16) -> Option<f64> {
        slot_fill_factor_at(self, slot, Wire::slot_fill_factor_conductor)
    }

    fn slot_fill_factor_overall_at(&self, slot: u16) -> Option<f64> {
        slot_fill_factor_at(self, slot, Wire::slot_fill_factor_overall)
    }

    fn end_winding_half_turn_length(&self, zone: Zone) -> Length {
        return self
            .winding()
            .map(|w| w.end_winding_half_turn_length(self.core(), zone))
            .unwrap_or_default();
    }

    fn carter_factor(&self) -> f64 {
        return self.core().carter_factor(self.core_air_gap());
    }

    fn coil_properties_iter<'a>(&'a self) -> Option<CoilPropertyIterator<'a>> {
        self.winding().map(|w| w.coil_properties_iter(self.core()))
    }

    fn coil_properties_at<'a>(&'a self, zone: Zone) -> Option<CoilProperties<'a>> {
        self.winding()
            .map(|w| w.coil_properties_at(self.core(), zone))
            .flatten()
    }

    fn air_gap_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        self.main_inductance(phase, spatial_order)
            + self.air_gap_leakage_inductance(phase, spatial_order)
    }

    fn leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        self.air_gap_leakage_inductance(phase, spatial_order)
            + self.slot_leakage_inductance(phase, spatial_order)
            + self.end_winding_leakage_inductance(phase, spatial_order)
    }

    fn inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        self.air_gap_inductance(phase, spatial_order)
            + self.slot_leakage_inductance(phase, spatial_order)
            + self.end_winding_leakage_inductance(phase, spatial_order)
    }
}

pub enum AssemblyRef<'a> {
    Rot(&'a RotAssembly),
    Lin(&'a LinAssembly),
}

impl<'a> crate::private::Sealed for AssemblyRef<'a> {}

impl<'a> AssemblyExt for AssemblyRef<'a> {
    fn core<'core>(&'core self) -> CoreRef<'core> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.core(),
            Self::Lin(lin_assembly) => lin_assembly.core(),
        }
    }

    fn winding(&self) -> Option<&dyn Winding> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.winding(),
            Self::Lin(lin_assembly) => lin_assembly.winding(),
        }
    }

    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.surface_magnet_assembly(),
            Self::Lin(lin_assembly) => lin_assembly.surface_magnet_assembly(),
        }
    }

    fn sleeve<'b>(&'b self) -> Option<Sleeve<'b>> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.sleeve(),
            Self::Lin(lin_assembly) => lin_assembly.sleeve(),
        }
    }

    fn effective_air_gap(&self) -> Length {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.effective_air_gap(),
            Self::Lin(lin_assembly) => lin_assembly.effective_air_gap(),
        }
    }

    fn core_air_gap(&self) -> Length {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.core_air_gap(),
            Self::Lin(lin_assembly) => lin_assembly.core_air_gap(),
        }
    }

    fn pole_coverage(&self) -> f64 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.pole_coverage(),
            Self::Lin(lin_assembly) => lin_assembly.pole_coverage(),
        }
    }

    fn core_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.core_mass(),
            Self::Lin(lin_assembly) => lin_assembly.core_mass(),
        }
    }

    fn wire_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.wire_mass(),
            Self::Lin(lin_assembly) => lin_assembly.wire_mass(),
        }
    }

    fn surface_magnets_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.surface_magnets_mass(),
            Self::Lin(lin_assembly) => lin_assembly.surface_magnets_mass(),
        }
    }

    fn interior_magnets_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.interior_magnets_mass(),
            Self::Lin(lin_assembly) => lin_assembly.interior_magnets_mass(),
        }
    }

    fn is_symmetric(&self) -> bool {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.is_symmetric(),
            Self::Lin(lin_assembly) => lin_assembly.is_symmetric(),
        }
    }

    fn pole_pairs(&self) -> NonZeroU16 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.pole_pairs(),
            Self::Lin(lin_assembly) => lin_assembly.pole_pairs(),
        }
    }

    fn slots(&self) -> u16 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.slots(),
            Self::Lin(lin_assembly) => lin_assembly.slots(),
        }
    }

    fn phases(&self) -> u16 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.phases(),
            Self::Lin(lin_assembly) => lin_assembly.phases(),
        }
    }

    fn num_surface_magnets(&self) -> usize {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.num_surface_magnets(),
            Self::Lin(lin_assembly) => lin_assembly.num_surface_magnets(),
        }
    }

    fn flux_linkage_per_air_gap_flux_density(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> Area {
        match self {
            Self::Rot(rot_assembly) => {
                rot_assembly.flux_linkage_per_air_gap_flux_density(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                lin_assembly.flux_linkage_per_air_gap_flux_density(phase, spatial_order)
            }
        }
    }

    fn current_to_electric_loading_conversion_factor(&self, phase: NonZeroU16) -> ReciprocalLength {
        match self {
            Self::Rot(rot_assembly) => {
                rot_assembly.current_to_electric_loading_conversion_factor(phase)
            }
            Self::Lin(lin_assembly) => {
                lin_assembly.current_to_electric_loading_conversion_factor(phase)
            }
        }
    }

    fn slot_opening_factor(&self, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.slot_opening_factor(spatial_order),
            Self::Lin(lin_assembly) => lin_assembly.slot_opening_factor(spatial_order),
        }
    }

    fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.winding_factor(phase, spatial_order),
            Self::Lin(lin_assembly) => lin_assembly.winding_factor(phase, spatial_order),
        }
    }

    fn resistance(&self, phase: NonZeroU16) -> VarQuantity<ElectricalResistance> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.resistance(phase),
            Self::Lin(lin_assembly) => lin_assembly.resistance(phase),
        }
    }

    fn main_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.main_inductance(phase, spatial_order),
            Self::Lin(lin_assembly) => lin_assembly.main_inductance(phase, spatial_order),
        }
    }

    fn air_gap_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => {
                rot_assembly.air_gap_leakage_inductance(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                lin_assembly.air_gap_leakage_inductance(phase, spatial_order)
            }
        }
    }

    fn end_winding_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => {
                rot_assembly.end_winding_leakage_inductance(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                lin_assembly.end_winding_leakage_inductance(phase, spatial_order)
            }
        }
    }

    fn slot_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.slot_leakage_inductance(phase, spatial_order),
            Self::Lin(lin_assembly) => lin_assembly.slot_leakage_inductance(phase, spatial_order),
        }
    }
}

pub enum AssemblyRefMut<'a> {
    Rot(&'a mut RotAssembly),
    Lin(&'a mut LinAssembly),
}

impl<'a> AssemblyRefMut<'a> {
    pub fn set_core_air_gap(&mut self, core_air_gap: Length) -> Result<(), Comparison<Length>> {
        match self {
            AssemblyRefMut::Rot(rot_assembly) => rot_assembly.set_core_air_gap(core_air_gap),
            AssemblyRefMut::Lin(lin_assembly) => lin_assembly.set_core_air_gap(core_air_gap),
        }
    }

    pub fn set_effective_air_gap(
        &mut self,
        effective_air_gap: Length,
    ) -> Result<(), Comparison<Length>> {
        match self {
            AssemblyRefMut::Rot(rot_assembly) => {
                rot_assembly.set_effective_air_gap(effective_air_gap)
            }
            AssemblyRefMut::Lin(lin_assembly) => {
                lin_assembly.set_effective_air_gap(effective_air_gap)
            }
        }
    }

    #[cfg(feature = "caching")]
    pub fn set_caching(&mut self, enable: bool) {
        match self {
            AssemblyRefMut::Rot(rot_assembly) => rot_assembly.set_caching(enable),
            AssemblyRefMut::Lin(lin_assembly) => lin_assembly.set_caching(enable),
        }
    }
}

impl<'a> crate::private::Sealed for AssemblyRefMut<'a> {}

impl<'a> AssemblyExt for AssemblyRefMut<'a> {
    fn core<'core>(&'core self) -> CoreRef<'core> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.core(),
            Self::Lin(lin_assembly) => lin_assembly.core(),
        }
    }

    fn winding(&self) -> Option<&dyn Winding> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.winding(),
            Self::Lin(lin_assembly) => lin_assembly.winding(),
        }
    }

    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.surface_magnet_assembly(),
            Self::Lin(lin_assembly) => lin_assembly.surface_magnet_assembly(),
        }
    }

    fn sleeve<'b>(&'b self) -> Option<Sleeve<'b>> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.sleeve(),
            Self::Lin(lin_assembly) => lin_assembly.sleeve(),
        }
    }

    fn effective_air_gap(&self) -> Length {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.effective_air_gap(),
            Self::Lin(lin_assembly) => lin_assembly.effective_air_gap(),
        }
    }

    fn core_air_gap(&self) -> Length {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.core_air_gap(),
            Self::Lin(lin_assembly) => lin_assembly.core_air_gap(),
        }
    }

    fn pole_coverage(&self) -> f64 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.pole_coverage(),
            Self::Lin(lin_assembly) => lin_assembly.pole_coverage(),
        }
    }

    fn core_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.core_mass(),
            Self::Lin(lin_assembly) => lin_assembly.core_mass(),
        }
    }

    fn wire_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.wire_mass(),
            Self::Lin(lin_assembly) => lin_assembly.wire_mass(),
        }
    }

    fn surface_magnets_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.surface_magnets_mass(),
            Self::Lin(lin_assembly) => lin_assembly.surface_magnets_mass(),
        }
    }

    fn interior_magnets_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.interior_magnets_mass(),
            Self::Lin(lin_assembly) => lin_assembly.interior_magnets_mass(),
        }
    }

    fn is_symmetric(&self) -> bool {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.is_symmetric(),
            Self::Lin(lin_assembly) => lin_assembly.is_symmetric(),
        }
    }

    fn pole_pairs(&self) -> NonZeroU16 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.pole_pairs(),
            Self::Lin(lin_assembly) => lin_assembly.pole_pairs(),
        }
    }

    fn slots(&self) -> u16 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.slots(),
            Self::Lin(lin_assembly) => lin_assembly.slots(),
        }
    }

    fn phases(&self) -> u16 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.phases(),
            Self::Lin(lin_assembly) => lin_assembly.phases(),
        }
    }

    fn num_surface_magnets(&self) -> usize {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.num_surface_magnets(),
            Self::Lin(lin_assembly) => lin_assembly.num_surface_magnets(),
        }
    }

    fn flux_linkage_per_air_gap_flux_density(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> Area {
        match self {
            Self::Rot(rot_assembly) => {
                rot_assembly.flux_linkage_per_air_gap_flux_density(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                lin_assembly.flux_linkage_per_air_gap_flux_density(phase, spatial_order)
            }
        }
    }

    fn current_to_electric_loading_conversion_factor(&self, phase: NonZeroU16) -> ReciprocalLength {
        match self {
            Self::Rot(rot_assembly) => {
                rot_assembly.current_to_electric_loading_conversion_factor(phase)
            }
            Self::Lin(lin_assembly) => {
                lin_assembly.current_to_electric_loading_conversion_factor(phase)
            }
        }
    }

    fn slot_opening_factor(&self, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.slot_opening_factor(spatial_order),
            Self::Lin(lin_assembly) => lin_assembly.slot_opening_factor(spatial_order),
        }
    }

    fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.winding_factor(phase, spatial_order),
            Self::Lin(lin_assembly) => lin_assembly.winding_factor(phase, spatial_order),
        }
    }

    fn resistance(&self, phase: NonZeroU16) -> VarQuantity<ElectricalResistance> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.resistance(phase),
            Self::Lin(lin_assembly) => lin_assembly.resistance(phase),
        }
    }

    fn main_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.main_inductance(phase, spatial_order),
            Self::Lin(lin_assembly) => lin_assembly.main_inductance(phase, spatial_order),
        }
    }

    fn air_gap_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => {
                rot_assembly.air_gap_leakage_inductance(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                lin_assembly.air_gap_leakage_inductance(phase, spatial_order)
            }
        }
    }

    fn end_winding_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => {
                rot_assembly.end_winding_leakage_inductance(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                lin_assembly.end_winding_leakage_inductance(phase, spatial_order)
            }
        }
    }

    fn slot_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.slot_leakage_inductance(phase, spatial_order),
            Self::Lin(lin_assembly) => lin_assembly.slot_leakage_inductance(phase, spatial_order),
        }
    }
}

fn slot_fill_factor_at<T: AssemblyExt + ?Sized>(
    assembly: &T,
    slot: u16,
    function: impl Fn(&dyn Wire, Area, std::num::NonZeroUsize) -> f64,
) -> Option<f64> {
    let winding = assembly.winding()?;

    if slot >= winding.slots().get() {
        return None;
    }

    let layers = winding.layers().get();

    let sum_sff: f64 = (0..layers)
        .into_iter()
        .map(|layer| {
            let zone = Zone::new(slot, layer);
            if let Some(c) = winding.coil_at(zone) {
                if let Some(zone_area) = assembly
                    .core()
                    .winding_zone_at(&winding.coil_layout(), zone)
                    .map(|c| Area::new::<square_meter>(c.area()))
                {
                    return function(&**c.wire(), zone_area, c.turns());
                }
            }
            0.0
        })
        .sum();

    return Some(sum_sff / f64::from(layers));
}

// /**
// Calculate typical current values from empirical values for the current
// density S. The values were taken from [MVP08], p. 580 (table 9.1.4)
// The current density values are then transformed to current values by taking
// the core and winding dimensions into account.
// */
// fn typical_currents(&self) -> Option<Vec<ElectricCurrent>> {
//     let winding = match self.winding() {
//         Some(wdg) => wdg,
//         None => return None,
//     };

//     // Values from [MVP08], p. 580 (table 9.1.4)
//     let current_densities = [
//         ElectricCurrentDensity::new::<ampere_per_square_millimeter>(1.5),
//         ElectricCurrentDensity::new::<ampere_per_square_millimeter>(3.0),
//         ElectricCurrentDensity::new::<ampere_per_square_millimeter>(8.0),
//     ];

//     let parallel_paths = winding.parallel_paths();
//     let turns_per_slot = winding.turns_in_slot(0);
//     let area_electrical = self.zone_area() *
// self.slot_fill_factor_conductor_at(0)?;

//     // Convert current density to current
//     let mut currents = Vec::with_capacity(current_densities.len());
//     for current_density in current_densities.into_iter() {
//         // SQRT_2 to go from effective to amplitude values
//         let current = current_density * SQRT_2 * area_electrical *
// parallel_paths as f64             / turns_per_slot as f64;
//         currents.push(current);
//     }
//     return Some(currents);
// }

// /**
// Calculate typical values for the electric loading. Those values are based on
// the currents calculated with `self.typical_currents()` */
// fn typical_electric_loading(&self) -> Option<Vec<ElectricCurrentLoading>> {
//     let currents = match self.typical_currents() {
//         Some(vals) => vals,
//         None => return None,
//     };

//     let mut loadings = Vec::with_capacity(currents.len());
//     for current in currents {
//         loadings.push(current * self.convert_current_to_electric_loading());
//     }
//     return Some(loadings);
// }
