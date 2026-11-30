//! This module provides [`AssemblyExt`] which defines the common interface of
//! all assemblies. See [crate::assembly] for details.

use std::num::NonZeroU16;

use compare_variables::Comparison;
use stem_core::planar_geo::prelude::*;
use stem_winding::prelude::*;

use crate::assembly::{AssemblyComponents, LinAssembly, RotAssembly, Sleeve};

#[cfg(feature = "cairo")]
use super::AssemblyDrawables;

#[cfg(feature = "serde")]
use serde::Serialize;

#[cfg(feature = "serde")]
use deserialize_untagged_verbose_error::DeserializeUntaggedVerboseError;

/// TODO Move me to upper-level crate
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

/// Reexports functions from [`Winding`] and [`CoreExt`] where both core and
/// winding are needed or which are expensive to calculate and are therefore
/// cached. All other functions can be found by accessing the
/// [`core`](AssemblyExt:core) or [`winding`](AssemblyExt:winding)directly.
pub trait AssemblyExt: crate::private::Sealed + planar_geo::prelude::ToBoundingBox {
    type Core<'a>: CoreExt
    where
        Self: 'a;

    fn core<'a>(&'a self) -> Self::Core<'a>;

    fn core_ref<'b>(&'b self) -> CoreRef<'b>;

    fn winding(&self) -> Option<&dyn Winding>;

    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly>;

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

    /// Returns the effective winding factor for the given phase and spatial
    /// order.
    ///
    /// This delegates to [`Winding::effective_winding_factor`] using the
    /// assembly's [`winding`](AssemblyExt::winding) and
    /// [`core`](AssemblyExt::core). If the assembly has no winding, this
    /// function returns 0.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `phase` and `spatial_order` combination. If so, it
    /// returns that value; otherwise, it calculates the resistance and stores
    /// the result in the cache. See the
    /// [module-level documentation](crate::assembly) for details.
    fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64;

    /// Returns the winding resistance for the given phase.
    ///
    /// This delegates to [`Winding::resistance`] using the assembly's
    /// [`winding`](AssemblyExt::winding) and [`core`](AssemblyExt::core). If
    /// the assembly has no winding, this function returns 0 Ω.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `phase`. If so, it returns that value; otherwise,
    /// it calculates the resistance and stores the result in the cache.. See
    /// the [module-level documentation](crate::assembly) for details.
    fn resistance(&self, phase: NonZeroU16) -> VarQuantity<ElectricalResistance>;

    /// Returns the main winding inductance for the given phase and spatial
    /// order.
    ///
    /// This delegates to [`Winding::main_inductance`] using the assembly's
    /// [`winding`](AssemblyExt::winding) and [`core`](AssemblyExt::core). If
    /// the assembly has no winding, this function returns 0 H.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `phase` and `spatial_order` combination. If so, it
    /// returns that value; otherwise, it calculates the resistance and stores
    /// the result in the cache. See the
    /// [module-level documentation](crate::assembly) for details.
    fn main_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance>;

    /// Returns the air gap leakage winding inductance for the given phase and
    /// spatial order.
    ///
    /// This delegates to [`Winding::air_gap_leakage_inductance`] using the
    /// assembly's [`winding`](AssemblyExt::winding) and
    /// [`core`](AssemblyExt::core). If the assembly has no winding, this
    /// function returns 0 H.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `phase` and `spatial_order` combination. If so, it
    /// returns that value; otherwise, it calculates the resistance and stores
    /// the result in the cache. See the
    /// [module-level documentation](crate::assembly) for details.
    fn air_gap_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance>;

    /// Returns the end winding leakage inductance for the given phase and
    /// spatial order.
    ///
    /// This delegates to [`Winding::end_winding_leakage_inductance`] using the
    /// assembly's [`winding`](AssemblyExt::winding) and
    /// [`core`](AssemblyExt::core). If the assembly has no winding, this
    /// function returns 0 H.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `phase` and `spatial_order` combination. If so, it
    /// returns that value; otherwise, it calculates the resistance and stores
    /// the result in the cache. See the
    /// [module-level documentation](crate::assembly) for details.
    fn end_winding_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance>;

    /// Returns the slot leakage inductance for the given phase and spatial
    /// order.
    ///
    /// This delegates to [`Winding::slot_leakage_inductance`] using the
    /// assembly's [`winding`](AssemblyExt::winding) and
    /// [`core`](AssemblyExt::core). If the assembly has no winding, this
    /// function returns 0 H.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `phase` and `spatial_order` combination. If so, it
    /// returns that value; otherwise, it calculates the resistance and stores
    /// the result in the cache. See the
    /// [module-level documentation](crate::assembly) for details.
    fn slot_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance>;

    fn is_stator(&self) -> bool;

    fn as_assembly_ref(&self) -> AssemblyRef<'_>;

    // =========================================================================

    /// Returns an iterator over the [`CoilProperties`], if the assembly holds
    /// a winding. Otherwise, returns `None` instead.
    ///
    /// This delegates to [`Winding::coil_properties_iter`] using the
    /// assembly's [`winding`](AssemblyExt::winding) and
    /// [`core`](AssemblyExt::core).
    fn coil_properties_iter<'a>(&'a self) -> Option<CoilPropertyIterator<'a>> {
        self.winding()
            .map(move |w| w.coil_properties_iter(self.core_ref()))
    }

    fn coil_properties_at<'a>(&'a self, zone: Zone) -> Option<CoilProperties<'a>> {
        self.winding()
            .map(|w| w.coil_properties_at(self.core_ref(), zone))
            .flatten()
    }

    fn lin_or_rot(&self) -> stem_core::LinOrRot {
        self.core().lin_or_rot()
    }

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
                w.coil_properties_iter(self.core().as_core_ref())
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
    fn winding_zone_drawables<'a>(
        &'a self,
        zone_config: &'a ZoneDrawablesConfig,
    ) -> Option<stem_winding::draw::WindingZoneDrawables<'a>> {
        self.winding()
            .map(|wdg| wdg.zone_drawables(self.core().as_core_ref(), zone_config))
    }

    fn sleeve_shape(&self) -> Option<Shape> {
        return self.sleeve().map(|sleeve| sleeve.shape());
    }

    #[cfg(feature = "cairo")]
    fn sleeve_drawable(&self) -> Option<Drawable> {
        return self.sleeve().map(|sleeve| sleeve.drawable());
    }

    fn components(&self) -> AssemblyComponents {
        let core_air_gap = self.core_air_gap();
        let linear_core_air_gap = if !self.is_stator()
            && self.lin_or_rot() == stem_core::LinOrRot::Lin
            && core_air_gap.is_finite()
        {
            Some(core_air_gap)
        } else {
            None
        };

        AssemblyComponents {
            core: Some(self.core().shape().clone()),
            sleeve: self.sleeve_shape(),
            surface_magnets: self.surface_magnets(false),
            interior_magnets: self.interior_magnets(false),
            winding_zones: self.winding_zones(),
            linear_core_air_gap,
        }
    }

    #[cfg(feature = "cairo")]
    fn drawables<'a>(
        &'a self,
        zone_config: &'a ZoneDrawablesConfig,
        split: bool,
    ) -> AssemblyDrawables<'a> {
        let core_air_gap = self.core_air_gap();
        let linear_core_air_gap = if !self.is_stator()
            && self.lin_or_rot() == stem_core::LinOrRot::Lin
            && core_air_gap.is_finite()
        {
            Some(core_air_gap)
        } else {
            None
        };

        AssemblyDrawables {
            core: Some(self.core().drawable().into()),
            sleeve: self.sleeve_drawable(),
            surface_magnets: self.surface_magnets(split),
            interior_magnets: self.interior_magnets(split),
            winding_zones: self.winding_zone_drawables(zone_config),
            linear_core_air_gap,
        }
    }

    fn slot_fill_factor_conductor_at(&self, slot: u16) -> Option<f64> {
        slot_fill_factor_at(self, slot, Wire::slot_fill_factor_conductor)
    }

    fn slot_fill_factor_overall_at(&self, slot: u16) -> Option<f64> {
        slot_fill_factor_at(self, slot, Wire::slot_fill_factor_overall)
    }

    fn end_winding_half_turn_length(&self, zone: Zone) -> Length {
        return self
            .winding()
            .map(|w| w.end_winding_half_turn_length(self.core().as_core_ref(), zone))
            .unwrap_or_default();
    }

    fn carter_factor(&self) -> f64 {
        return self.core().carter_factor(self.core_air_gap());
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

#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, DeserializeUntaggedVerboseError))]
pub enum Assembly {
    Rot(RotAssembly),
    Lin(LinAssembly),
}

impl Assembly {
    pub fn set_is_stator(&mut self, is_stator: bool) {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.set_is_stator(is_stator),
            Self::Lin(lin_assembly) => lin_assembly.set_is_stator(is_stator),
        }
    }

    #[cfg(feature = "caching")]
    pub fn set_caching(&mut self, enable: bool) {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.set_caching(enable),
            Self::Lin(lin_assembly) => lin_assembly.set_caching(enable),
        }
    }

    pub fn set_core_air_gap(&mut self, core_air_gap: Length) -> Result<(), Comparison<Length>> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.set_core_air_gap(core_air_gap),
            Self::Lin(lin_assembly) => lin_assembly.set_core_air_gap(core_air_gap),
        }
    }

    pub fn set_effective_air_gap(
        &mut self,
        effective_air_gap: Length,
    ) -> Result<(), Comparison<Length>> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.set_effective_air_gap(effective_air_gap),
            Self::Lin(lin_assembly) => lin_assembly.set_effective_air_gap(effective_air_gap),
        }
    }
}

impl From<RotAssembly> for Assembly {
    fn from(value: RotAssembly) -> Self {
        Self::Rot(value)
    }
}

impl From<LinAssembly> for Assembly {
    fn from(value: LinAssembly) -> Self {
        Self::Lin(value)
    }
}

impl crate::private::Sealed for Assembly {}

impl ToBoundingBox for Assembly {
    fn bounding_box(&self) -> BoundingBox {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.bounding_box(),
            Self::Lin(lin_assembly) => lin_assembly.bounding_box(),
        }
    }
}

impl AssemblyExt for Assembly {
    type Core<'a> = CoreRef<'a>;

    fn is_stator(&self) -> bool {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.is_stator(),
            Self::Lin(lin_assembly) => lin_assembly.is_stator(),
        }
    }

    fn core(&self) -> Self::Core<'_> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.core().as_core_ref(),
            Self::Lin(lin_assembly) => lin_assembly.core().as_core_ref(),
        }
    }

    fn core_ref<'a>(&'a self) -> CoreRef<'a> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.core_ref(),
            Self::Lin(lin_assembly) => lin_assembly.core_ref(),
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

    fn as_assembly_ref(&self) -> AssemblyRef<'_> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.into(),
            Self::Lin(lin_assembly) => lin_assembly.into(),
        }
    }
}

#[derive(Clone)]
pub enum AssemblyRef<'a> {
    Rot(&'a RotAssembly),
    Lin(&'a LinAssembly),
}

impl<'a> From<&'a RotAssembly> for AssemblyRef<'a> {
    fn from(value: &'a RotAssembly) -> Self {
        Self::Rot(value)
    }
}

impl<'a> From<&'a LinAssembly> for AssemblyRef<'a> {
    fn from(value: &'a LinAssembly) -> Self {
        Self::Lin(value)
    }
}

impl<'a> crate::private::Sealed for AssemblyRef<'a> {}

impl<'a> ToBoundingBox for AssemblyRef<'a> {
    fn bounding_box(&self) -> BoundingBox {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.bounding_box(),
            Self::Lin(lin_assembly) => lin_assembly.bounding_box(),
        }
    }
}

impl<'a> AssemblyExt for AssemblyRef<'a> {
    type Core<'b>
        = CoreRef<'b>
    where
        Self: 'b;

    fn is_stator(&self) -> bool {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).is_stator(),
            Self::Lin(lin_assembly) => (*lin_assembly).is_stator(),
        }
    }

    fn core(&self) -> Self::Core<'_> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).core().as_core_ref(),
            Self::Lin(lin_assembly) => (*lin_assembly).core().as_core_ref(),
        }
    }

    fn core_ref<'b>(&'b self) -> CoreRef<'b> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).core_ref(),
            Self::Lin(lin_assembly) => (*lin_assembly).core_ref(),
        }
    }

    fn winding(&self) -> Option<&dyn Winding> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).winding(),
            Self::Lin(lin_assembly) => (*lin_assembly).winding(),
        }
    }

    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).surface_magnet_assembly(),
            Self::Lin(lin_assembly) => (*lin_assembly).surface_magnet_assembly(),
        }
    }

    fn sleeve<'b>(&'b self) -> Option<Sleeve<'b>> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).sleeve(),
            Self::Lin(lin_assembly) => (*lin_assembly).sleeve(),
        }
    }

    fn effective_air_gap(&self) -> Length {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).effective_air_gap(),
            Self::Lin(lin_assembly) => (*lin_assembly).effective_air_gap(),
        }
    }

    fn core_air_gap(&self) -> Length {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).core_air_gap(),
            Self::Lin(lin_assembly) => (*lin_assembly).core_air_gap(),
        }
    }

    fn pole_coverage(&self) -> f64 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).pole_coverage(),
            Self::Lin(lin_assembly) => (*lin_assembly).pole_coverage(),
        }
    }

    fn core_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).core_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).core_mass(),
        }
    }

    fn wire_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).wire_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).wire_mass(),
        }
    }

    fn surface_magnets_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).surface_magnets_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).surface_magnets_mass(),
        }
    }

    fn interior_magnets_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).interior_magnets_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).interior_magnets_mass(),
        }
    }

    fn is_symmetric(&self) -> bool {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).is_symmetric(),
            Self::Lin(lin_assembly) => (*lin_assembly).is_symmetric(),
        }
    }

    fn pole_pairs(&self) -> NonZeroU16 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).pole_pairs(),
            Self::Lin(lin_assembly) => (*lin_assembly).pole_pairs(),
        }
    }

    fn slots(&self) -> u16 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).slots(),
            Self::Lin(lin_assembly) => (*lin_assembly).slots(),
        }
    }

    fn phases(&self) -> u16 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).phases(),
            Self::Lin(lin_assembly) => (*lin_assembly).phases(),
        }
    }

    fn num_surface_magnets(&self) -> usize {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).num_surface_magnets(),
            Self::Lin(lin_assembly) => (*lin_assembly).num_surface_magnets(),
        }
    }

    fn flux_linkage_per_air_gap_flux_density(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> Area {
        match self {
            Self::Rot(rot_assembly) => {
                (*rot_assembly).flux_linkage_per_air_gap_flux_density(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                (*lin_assembly).flux_linkage_per_air_gap_flux_density(phase, spatial_order)
            }
        }
    }

    fn current_to_electric_loading_conversion_factor(&self, phase: NonZeroU16) -> ReciprocalLength {
        match self {
            Self::Rot(rot_assembly) => {
                (*rot_assembly).current_to_electric_loading_conversion_factor(phase)
            }
            Self::Lin(lin_assembly) => {
                (*lin_assembly).current_to_electric_loading_conversion_factor(phase)
            }
        }
    }

    fn slot_opening_factor(&self, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).slot_opening_factor(spatial_order),
            Self::Lin(lin_assembly) => (*lin_assembly).slot_opening_factor(spatial_order),
        }
    }

    fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).winding_factor(phase, spatial_order),
            Self::Lin(lin_assembly) => (*lin_assembly).winding_factor(phase, spatial_order),
        }
    }

    fn resistance(&self, phase: NonZeroU16) -> VarQuantity<ElectricalResistance> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).resistance(phase),
            Self::Lin(lin_assembly) => (*lin_assembly).resistance(phase),
        }
    }

    fn main_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).main_inductance(phase, spatial_order),
            Self::Lin(lin_assembly) => (*lin_assembly).main_inductance(phase, spatial_order),
        }
    }

    fn air_gap_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => {
                (*rot_assembly).air_gap_leakage_inductance(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                (*lin_assembly).air_gap_leakage_inductance(phase, spatial_order)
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
                (*rot_assembly).end_winding_leakage_inductance(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                (*lin_assembly).end_winding_leakage_inductance(phase, spatial_order)
            }
        }
    }

    fn slot_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => {
                (*rot_assembly).slot_leakage_inductance(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                (*lin_assembly).slot_leakage_inductance(phase, spatial_order)
            }
        }
    }

    fn as_assembly_ref(&self) -> AssemblyRef<'_> {
        self.clone()
    }
}

pub enum AssemblyRefMut<'a> {
    Rot(&'a mut RotAssembly),
    Lin(&'a mut LinAssembly),
}

impl<'a> From<&'a mut RotAssembly> for AssemblyRefMut<'a> {
    fn from(value: &'a mut RotAssembly) -> Self {
        Self::Rot(value)
    }
}

impl<'a> From<&'a mut LinAssembly> for AssemblyRefMut<'a> {
    fn from(value: &'a mut LinAssembly) -> Self {
        Self::Lin(value)
    }
}

impl<'a> AssemblyRefMut<'a> {
    pub fn set_is_stator(&mut self, is_stator: bool) {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).set_is_stator(is_stator),
            Self::Lin(lin_assembly) => (*lin_assembly).set_is_stator(is_stator),
        }
    }

    pub fn set_core_air_gap(&mut self, core_air_gap: Length) -> Result<(), Comparison<Length>> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).set_core_air_gap(core_air_gap),
            Self::Lin(lin_assembly) => (*lin_assembly).set_core_air_gap(core_air_gap),
        }
    }

    pub fn set_effective_air_gap(
        &mut self,
        effective_air_gap: Length,
    ) -> Result<(), Comparison<Length>> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).set_effective_air_gap(effective_air_gap),
            Self::Lin(lin_assembly) => (*lin_assembly).set_effective_air_gap(effective_air_gap),
        }
    }

    #[cfg(feature = "caching")]
    pub fn set_caching(&mut self, enable: bool) {
        match self {
            AssemblyRefMut::Rot(rot_assembly) => (*rot_assembly).set_caching(enable),
            AssemblyRefMut::Lin(lin_assembly) => (*lin_assembly).set_caching(enable),
        }
    }
}

impl<'a> crate::private::Sealed for AssemblyRefMut<'a> {}

impl<'a> ToBoundingBox for AssemblyRefMut<'a> {
    fn bounding_box(&self) -> BoundingBox {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.bounding_box(),
            Self::Lin(lin_assembly) => lin_assembly.bounding_box(),
        }
    }
}

impl<'a> AssemblyExt for AssemblyRefMut<'a> {
    type Core<'b>
        = CoreRef<'b>
    where
        Self: 'b;

    fn is_stator(&self) -> bool {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).is_stator(),
            Self::Lin(lin_assembly) => (*lin_assembly).is_stator(),
        }
    }

    fn core(&self) -> Self::Core<'_> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).core().as_core_ref(),
            Self::Lin(lin_assembly) => (*lin_assembly).core().as_core_ref(),
        }
    }

    fn core_ref<'b>(&'b self) -> CoreRef<'b> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).core_ref(),
            Self::Lin(lin_assembly) => (*lin_assembly).core_ref(),
        }
    }

    fn winding(&self) -> Option<&dyn Winding> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).winding(),
            Self::Lin(lin_assembly) => (*lin_assembly).winding(),
        }
    }

    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).surface_magnet_assembly(),
            Self::Lin(lin_assembly) => (*lin_assembly).surface_magnet_assembly(),
        }
    }

    fn sleeve<'b>(&'b self) -> Option<Sleeve<'b>> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).sleeve(),
            Self::Lin(lin_assembly) => (*lin_assembly).sleeve(),
        }
    }

    fn effective_air_gap(&self) -> Length {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).effective_air_gap(),
            Self::Lin(lin_assembly) => (*lin_assembly).effective_air_gap(),
        }
    }

    fn core_air_gap(&self) -> Length {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).core_air_gap(),
            Self::Lin(lin_assembly) => (*lin_assembly).core_air_gap(),
        }
    }

    fn pole_coverage(&self) -> f64 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).pole_coverage(),
            Self::Lin(lin_assembly) => (*lin_assembly).pole_coverage(),
        }
    }

    fn core_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).core_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).core_mass(),
        }
    }

    fn wire_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).wire_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).wire_mass(),
        }
    }

    fn surface_magnets_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).surface_magnets_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).surface_magnets_mass(),
        }
    }

    fn interior_magnets_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).interior_magnets_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).interior_magnets_mass(),
        }
    }

    fn is_symmetric(&self) -> bool {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).is_symmetric(),
            Self::Lin(lin_assembly) => (*lin_assembly).is_symmetric(),
        }
    }

    fn pole_pairs(&self) -> NonZeroU16 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).pole_pairs(),
            Self::Lin(lin_assembly) => (*lin_assembly).pole_pairs(),
        }
    }

    fn slots(&self) -> u16 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).slots(),
            Self::Lin(lin_assembly) => (*lin_assembly).slots(),
        }
    }

    fn phases(&self) -> u16 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).phases(),
            Self::Lin(lin_assembly) => (*lin_assembly).phases(),
        }
    }

    fn num_surface_magnets(&self) -> usize {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).num_surface_magnets(),
            Self::Lin(lin_assembly) => (*lin_assembly).num_surface_magnets(),
        }
    }

    fn flux_linkage_per_air_gap_flux_density(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> Area {
        match self {
            Self::Rot(rot_assembly) => {
                (*rot_assembly).flux_linkage_per_air_gap_flux_density(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                (*lin_assembly).flux_linkage_per_air_gap_flux_density(phase, spatial_order)
            }
        }
    }

    fn current_to_electric_loading_conversion_factor(&self, phase: NonZeroU16) -> ReciprocalLength {
        match self {
            Self::Rot(rot_assembly) => {
                (*rot_assembly).current_to_electric_loading_conversion_factor(phase)
            }
            Self::Lin(lin_assembly) => {
                (*lin_assembly).current_to_electric_loading_conversion_factor(phase)
            }
        }
    }

    fn slot_opening_factor(&self, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).slot_opening_factor(spatial_order),
            Self::Lin(lin_assembly) => (*lin_assembly).slot_opening_factor(spatial_order),
        }
    }

    fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).winding_factor(phase, spatial_order),
            Self::Lin(lin_assembly) => (*lin_assembly).winding_factor(phase, spatial_order),
        }
    }

    fn resistance(&self, phase: NonZeroU16) -> VarQuantity<ElectricalResistance> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).resistance(phase),
            Self::Lin(lin_assembly) => (*lin_assembly).resistance(phase),
        }
    }

    fn main_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).main_inductance(phase, spatial_order),
            Self::Lin(lin_assembly) => (*lin_assembly).main_inductance(phase, spatial_order),
        }
    }

    fn air_gap_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => {
                (*rot_assembly).air_gap_leakage_inductance(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                (*lin_assembly).air_gap_leakage_inductance(phase, spatial_order)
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
                (*rot_assembly).end_winding_leakage_inductance(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                (*lin_assembly).end_winding_leakage_inductance(phase, spatial_order)
            }
        }
    }

    fn slot_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => {
                (*rot_assembly).slot_leakage_inductance(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                (*lin_assembly).slot_leakage_inductance(phase, spatial_order)
            }
        }
    }

    fn as_assembly_ref(&self) -> AssemblyRef<'_> {
        match self {
            Self::Rot(rot_assembly) => (&**rot_assembly).into(),
            Self::Lin(lin_assembly) => (&**lin_assembly).into(),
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
