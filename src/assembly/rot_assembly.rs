//! This module provides [`RotAssembly`] - a stator or rotor assembly for rotary
//! machines. See [crate::assembly] for details.

use std::{f64::consts::PI, num::NonZeroU16, sync::Arc};

use compare_variables::{Comparison, compare_variables};
use stem_winding::prelude::*;

use planar_geo::prelude::{BoundingBox, ToBoundingBox};

use super::{AssemblyConstCache, AssemblyExt, Sleeve, SleeveDef};
use crate::{error::Error, private};

#[cfg(feature = "caching")]
use super::AssemblyMapCache;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct RotAssembly {
    core: RotCore,
    winding: Option<Arc<dyn Winding>>,
    surface_magnet_assembly: Option<MagnetAssembly>,
    sleeve: Option<SleeveDef>,
    #[cfg_attr(feature = "serde", serde(skip))]
    const_cache: AssemblyConstCache,
    #[cfg_attr(feature = "serde", serde(skip))]
    #[cfg(feature = "caching")]
    map_cache: Option<AssemblyMapCache>,
    #[cfg_attr(feature = "serde", serde(skip))]
    is_stator: bool,
}

impl RotAssembly {
    pub fn new(
        core: RotCore,
        winding: Option<Arc<dyn Winding>>,
        surface_magnet_assembly: Option<MagnetAssembly>,
        sleeve: Option<SleeveDef>,
    ) -> Result<Self, Error> {
        return Self::with_tolerance(
            core,
            winding,
            surface_magnet_assembly,
            sleeve,
            planar_geo::DEFAULT_EPSILON,
            planar_geo::DEFAULT_MAX_RELATIVE,
        );
    }

    pub fn with_tolerance(
        core: RotCore,
        winding: Option<Arc<dyn Winding>>,
        surface_magnet_assembly: Option<MagnetAssembly>,
        sleeve: Option<SleeveDef>,
        epsilon: f64,
        max_relative: f64,
    ) -> Result<Self, Error> {
        let coil_layout = if let Some(wdg) = winding.as_ref() {
            // Check if the core is windable
            if !core.is_windable() {
                return Err(Error::CoreNotWindable);
            }

            let pole_pairs_core = core.pole_pairs().get();
            let pole_pairs_winding = wdg.pole_pairs().get();
            compare_variables!(pole_pairs_core == pole_pairs_winding)?;

            // If the core is slotted, check if the number of core slots corresponds to the
            // number of winding slots
            if core.slotted() {
                let slots_core = core.slots();
                let slots_winding = wdg.slots().get();
                compare_variables!(slots_core == slots_winding)?;
            }
            wdg.coil_layout()
        } else {
            CoilLayout::Single
        };

        // Collision check
        core.assembly_check(
            &coil_layout,
            surface_magnet_assembly.as_ref(),
            epsilon,
            max_relative,
        )?;

        let const_cache = AssemblyConstCache::new(
            core.as_core_ref(),
            sleeve
                .as_ref()
                .map(|s| Sleeve::new(&s, core.as_core_ref(), surface_magnet_assembly.as_ref())),
            winding.as_deref(),
            surface_magnet_assembly.as_ref(),
        );

        #[cfg(feature = "caching")]
        let map_cache = match winding.as_ref() {
            Some(wdg) => Some(AssemblyMapCache::new(wdg.phases().get().into())),
            None => None,
        };

        return Ok(Self {
            core,
            winding,
            surface_magnet_assembly,
            sleeve,
            is_stator: true,
            const_cache,
            #[cfg(feature = "caching")]
            map_cache,
        });
    }

    pub fn set_is_stator(&mut self, is_stator: bool) {
        self.is_stator = is_stator;
    }

    #[cfg(feature = "caching")]
    pub fn enable_caching(&mut self, enable: bool) {
        if enable {
            self.map_cache = Some(AssemblyMapCache::new(self.phases().into()));
        } else {
            self.map_cache = None;
        }
    }

    pub fn set_core_air_gap(&mut self, core_air_gap: Length) -> Result<(), Comparison<Length>> {
        let zero = Length::new::<meter>(0.0);
        compare_variables!(core_air_gap >= zero)?;
        self.const_cache.core_air_gap = core_air_gap;

        #[cfg(feature = "caching")]
        {
            // Setting a new air gap invalidates the cache
            self.map_cache.as_ref().inspect(|c| c.clear());
        }

        Ok(())
    }

    pub fn set_effective_air_gap(
        &mut self,
        effective_air_gap: Length,
    ) -> Result<(), Comparison<Length>> {
        let zero = Length::new::<meter>(0.0);
        compare_variables!(effective_air_gap >= zero)?;
        self.const_cache.effective_air_gap = effective_air_gap;

        #[cfg(feature = "caching")]
        {
            // Setting a new air gap invalidates the cache
            self.map_cache.as_ref().inspect(|c| c.clear());
        }

        Ok(())
    }

    /// Return the air gap radius of the component.
    pub fn air_gap_radius(&self) -> Length {
        air_gap_radius(
            &self.core,
            self.surface_magnet_assembly.as_ref(),
            self.sleeve.as_ref(),
        )
    }

    /// Return the yoke radius of the component.
    pub fn yoke_radius(&self) -> Length {
        return self.core().yoke_radius();
    }

    /// Return true if the component is an outer part of the motor motor.
    pub fn is_outer(&self) -> bool {
        return self.yoke_radius() > self.air_gap_radius();
    }

    /**
    Return the magnetic air gap radius. For a core without surface magnets, this value is equivalent to self.air_gap_radius().
    If the core has surface magnets, the effective air gap width is reduced slightly because the magnetic permeability of the magnet
    material is slightly larger than that of air.
    */
    pub fn magnetic_air_gap_radius(&self) -> Length {
        /*
        New approach to consider that the magnet permeability is higher than
        that of air. The old approach implemented in "Sinus-Servo Programmplan.pdf"
        calculates the magnetic air gap for use in the inductance calculation only as follows:
        δ_mag_dash = (δ_geo+Magnet.t)*carter_factors - (1-mu_r)*Magnet.t
        The new approach is modelled after the magnetic resistance calculation
        in magnetic equivalent circuit models, where mu_r appears in the denominator
        of the resistance. If the magnet would have infinite permeability,
        the magnetic air gap would be equivalent to the geometric one, which is
        physically correct (in contrast, the old approach leads to a infinite negative
        air gap)
        */
        let offset = match self.surface_magnet_assembly() {
            Some(magnet_assembly) => {
                let magnet = magnet_assembly.magnet();
                magnet.thickness() / magnet.material().relative_permeability().eval(&[])
            }
            None => Length::new::<meter>(0.0),
        };
        if self.is_outer() {
            return self.air_gap_radius() - offset;
        } else {
            return self.air_gap_radius() + offset;
        }
    }

    // =========================================================================================

    /**
    Return the inertia of the component in kg * m^2. This is a simple approximation where the core is assumed to be a hollow cylinder.
     */
    pub fn inertia(&self) -> VarQuantity<MomentOfInertia> {
        use uom::typenum::P4;

        let core = self.core();
        return VarQuantity::from(
            1.0 / 2.0
                * core.axial_length()
                * PI
                * (core.air_gap_radius().powi(P4::new()) - core.yoke_radius().powi(P4::new()))
                    .abs(),
        ) * core.material().mass_density();
    }
}

impl crate::private::Sealed for RotAssembly {}

impl ToBoundingBox for RotAssembly {
    fn bounding_box(&self) -> BoundingBox {
        if self.is_outer() {
            self.core().shape().bounding_box()
        } else {
            let ag = self.air_gap_radius().get::<meter>();
            BoundingBox::new(-ag, ag, -ag, ag)
        }
    }
}

impl AssemblyExt for RotAssembly {
    type Core<'a> = &'a RotCore;

    fn is_stator(&self) -> bool {
        self.is_stator
    }

    fn core(&self) -> Self::Core<'_> {
        &self.core
    }

    fn core_ref<'a>(&'a self) -> CoreRef<'a> {
        self.core.as_core_ref()
    }

    fn winding(&self) -> Option<&dyn Winding> {
        self.winding.as_ref().map(|w| &**w)
    }

    fn interior_magnet_assemblies(&self) -> &[MagnetAssembly] {
        self.core().interior_magnet_assemblies()
    }

    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly> {
        self.surface_magnet_assembly.as_ref()
    }

    fn sleeve<'a>(&'a self) -> Option<super::Sleeve<'a>> {
        self.sleeve
            .as_ref()
            .map(|s| Sleeve::new(s, self.core().as_core_ref(), self.surface_magnet_assembly()))
    }

    fn effective_air_gap(&self) -> Length {
        self.const_cache.effective_air_gap
    }

    fn core_air_gap(&self) -> Length {
        self.const_cache.core_air_gap
    }

    fn pole_coverage(&self) -> f64 {
        self.const_cache.pole_coverage
    }

    fn core_mass(&self) -> &VarQuantity<Mass> {
        &self.const_cache.core_mass
    }

    fn sleeve_mass(&self) -> &VarQuantity<Mass> {
        &self.const_cache.sleeve_mass
    }

    fn winding_mass(&self) -> &VarQuantity<Mass> {
        &self.const_cache.winding_mass
    }

    fn surface_magnets_mass(&self) -> &VarQuantity<Mass> {
        &self.const_cache.surface_magnets_mass
    }

    fn interior_magnets_mass(&self) -> &VarQuantity<Mass> {
        &self.const_cache.interior_magnets_mass
    }

    fn is_symmetric(&self) -> bool {
        self.const_cache.is_symmetric
    }

    fn pole_pairs(&self) -> NonZeroU16 {
        self.const_cache.pole_pairs
    }

    fn slots(&self) -> u16 {
        self.const_cache.slots
    }

    fn phases(&self) -> u16 {
        self.const_cache.phases
    }

    fn num_surface_magnets(&self) -> usize {
        self.const_cache.num_surface_magnets
    }

    fn flux_linkage_per_air_gap_flux_density(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> Area {
        self.winding()
            .map(|wdg| {
                let calculate = || {
                    wdg.flux_linkage_per_air_gap_flux_density(
                        self.core().as_core_ref(),
                        phase,
                        spatial_order,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
                    let key = super::PhaseSpatialOrderKey {
                        phase,
                        spatial_order,
                    };
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.flux_linkage_per_air_gap_flux_density.get(key),
                        |cache, key, value| {
                            cache
                                .flux_linkage_per_air_gap_flux_density
                                .insert(key, value)
                        },
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn current_to_electric_loading_conversion_factor(&self, phase: NonZeroU16) -> ReciprocalLength {
        self.winding()
            .map(|wdg| {
                let calculate = || {
                    stem_winding::winding::current_to_electric_loading_conversion_factor(
                        wdg.series_turns_per_phase_float(phase),
                        wdg.phases().get(),
                        self.core().air_gap_length(),
                    )
                };

                #[cfg(feature = "caching")]
                {
                    let key = phase.get();
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.current_to_electric_loading_conversion_factor.get(key),
                        |cache, key, value| {
                            cache
                                .current_to_electric_loading_conversion_factor
                                .insert(key, value)
                        },
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn slot_opening_factor(&self, spatial_order: SpatialOrder) -> f64 {
        let calculate = || self.core().slot_opening_factor(spatial_order);

        #[cfg(feature = "caching")]
        {
            let key = spatial_order;
            crate::cached(
                key,
                self.map_cache.as_ref(),
                |cache, key| cache.slot_opening_factor.get(key),
                |cache, key, value| cache.slot_opening_factor.insert(key, value),
                calculate,
            )
        }
        #[cfg(not(feature = "caching"))]
        {
            calculate()
        }
    }

    fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64 {
        self.winding()
            .map(|wdg| {
                let calculate = || {
                    wdg.effective_winding_factor(
                        self.core().as_core_ref(),
                        phase,
                        spatial_order,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
                    let key = super::PhaseSpatialOrderKey {
                        phase,
                        spatial_order,
                    };
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.winding_factor.get(key),
                        |cache, key, value| cache.winding_factor.insert(key, value),
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn resistance(&self, phase: NonZeroU16) -> VarQuantity<ElectricalResistance> {
        self.winding()
            .map(|wdg| {
                let calculate = || wdg.resistance(self.core().as_core_ref(), phase);

                #[cfg(feature = "caching")]
                {
                    let key = phase.get();
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.resistance.get(key),
                        |cache, key, value| cache.resistance.insert(key, value),
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn main_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        self.winding()
            .map(|wdg| {
                let calculate = || {
                    wdg.main_inductance(
                        self.core().as_core_ref(),
                        phase,
                        spatial_order,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
                    let key = super::PhaseSpatialOrderKey {
                        phase,
                        spatial_order,
                    };
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.main_inductance.get(key),
                        |cache, key, value| cache.main_inductance.insert(key, value),
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn air_gap_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        self.winding()
            .map(|wdg| {
                let calculate = || {
                    wdg.air_gap_leakage_inductance(
                        self.core().as_core_ref(),
                        phase,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
                    let key = phase.get();
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.air_gap_leakage_inductance.get(key),
                        |cache, key, value| cache.air_gap_leakage_inductance.insert(key, value),
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn end_winding_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        self.winding()
            .map(|wdg| {
                let calculate = || {
                    wdg.end_winding_leakage_inductance(
                        self.core().as_core_ref(),
                        phase,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
                    let key = phase.get();
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.end_winding_leakage_inductance.get(key),
                        |cache, key, value| cache.end_winding_leakage_inductance.insert(key, value),
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn slot_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        self.winding()
            .map(|wdg| {
                let calculate = || {
                    wdg.slot_leakage_inductance(
                        self.core().as_core_ref(),
                        phase,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
                    let key = phase.get();
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.slot_leakage_inductance.get(key),
                        |cache, key, value| cache.slot_leakage_inductance.insert(key, value),
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn as_assembly_ref(&self) -> super::AssemblyRef<'_> {
        super::AssemblyRef::Rot(self)
    }

    #[cfg(feature = "caching")]
    fn caching_enabled(&self) -> bool {
        self.map_cache.is_some()
    }
}

impl<'a> private::Sealed for &'a RotAssembly {}

impl<'a> ToBoundingBox for &'a RotAssembly {
    fn bounding_box(&self) -> BoundingBox {
        (*self).bounding_box()
    }
}

impl<'a> AssemblyExt for &'a RotAssembly {
    type Core<'b>
        = &'b RotCore
    where
        Self: 'b;

    fn core(&self) -> Self::Core<'_> {
        (*self).core()
    }

    fn core_ref<'b>(&'b self) -> CoreRef<'b> {
        self.core.as_core_ref()
    }

    fn winding(&self) -> Option<&dyn Winding> {
        (*self).winding()
    }

    fn interior_magnet_assemblies(&self) -> &[MagnetAssembly] {
        (*self).interior_magnet_assemblies()
    }

    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly> {
        (*self).surface_magnet_assembly()
    }

    fn sleeve<'sleeve>(&'sleeve self) -> Option<Sleeve<'sleeve>> {
        (*self).sleeve()
    }

    fn effective_air_gap(&self) -> Length {
        (*self).effective_air_gap()
    }

    fn core_air_gap(&self) -> Length {
        (*self).core_air_gap()
    }

    fn pole_coverage(&self) -> f64 {
        (*self).pole_coverage()
    }

    fn core_mass(&self) -> &VarQuantity<Mass> {
        (*self).core_mass()
    }

    fn sleeve_mass(&self) -> &VarQuantity<Mass> {
        (*self).sleeve_mass()
    }

    fn winding_mass(&self) -> &VarQuantity<Mass> {
        (*self).winding_mass()
    }

    fn surface_magnets_mass(&self) -> &VarQuantity<Mass> {
        (*self).surface_magnets_mass()
    }

    fn interior_magnets_mass(&self) -> &VarQuantity<Mass> {
        (*self).interior_magnets_mass()
    }

    fn is_symmetric(&self) -> bool {
        (*self).is_symmetric()
    }

    fn pole_pairs(&self) -> NonZeroU16 {
        (*self).pole_pairs()
    }

    fn slots(&self) -> u16 {
        (*self).slots()
    }

    fn phases(&self) -> u16 {
        (*self).phases()
    }

    fn num_surface_magnets(&self) -> usize {
        (*self).num_surface_magnets()
    }

    fn flux_linkage_per_air_gap_flux_density(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> Area {
        (*self).flux_linkage_per_air_gap_flux_density(phase, spatial_order)
    }

    fn current_to_electric_loading_conversion_factor(&self, phase: NonZeroU16) -> ReciprocalLength {
        (*self).current_to_electric_loading_conversion_factor(phase)
    }

    fn slot_opening_factor(&self, spatial_order: SpatialOrder) -> f64 {
        (*self).slot_opening_factor(spatial_order)
    }

    fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64 {
        (*self).winding_factor(phase, spatial_order)
    }

    fn resistance(&self, phase: NonZeroU16) -> VarQuantity<ElectricalResistance> {
        (*self).resistance(phase)
    }

    fn main_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        (*self).main_inductance(phase, spatial_order)
    }

    fn air_gap_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        (*self).air_gap_leakage_inductance(phase)
    }

    fn end_winding_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        (*self).end_winding_leakage_inductance(phase)
    }

    fn slot_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        (*self).slot_leakage_inductance(phase)
    }

    fn coil_properties_at<'assembly>(
        &'assembly self,
        zone: Zone,
    ) -> Option<CoilProperties<'assembly>> {
        (*self).coil_properties_at(zone)
    }

    fn is_stator(&self) -> bool {
        (*self).is_stator()
    }

    fn as_assembly_ref(&self) -> super::AssemblyRef<'_> {
        super::AssemblyRef::Rot(*self)
    }

    #[cfg(feature = "caching")]
    fn caching_enabled(&self) -> bool {
        (*self).caching_enabled()
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for RotAssembly {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use super::infinite_length;

        fn default_epsilon() -> f64 {
            planar_geo::DEFAULT_EPSILON
        }

        fn default_max_relative() -> f64 {
            planar_geo::DEFAULT_MAX_RELATIVE
        }

        fn default_true() -> bool {
            true
        }

        #[derive(Deserialize)]
        #[serde(rename = "RotAssembly")]
        struct RotAssemblySerde {
            core: RotCore,
            #[serde(default)]
            winding: Option<Arc<dyn Winding>>,
            #[serde(default)]
            surface_magnet_assembly: Option<MagnetAssembly>,
            #[serde(default)]
            sleeve: Option<SleeveDef>,
            #[serde(default = "default_epsilon")]
            epsilon: f64,
            #[serde(default = "default_max_relative")]
            max_relative: f64,
            #[serde(default = "infinite_length")]
            #[serde(deserialize_with = "deserialize_quantity")]
            core_air_gap: Length,
            #[serde(default = "infinite_length")]
            #[serde(deserialize_with = "deserialize_quantity")]
            effective_air_gap: Length,
            #[serde(default = "default_true")]
            is_stator: bool,
            #[cfg(feature = "caching")]
            #[serde(default)]
            enable_caching: Option<bool>,
        }

        let de = RotAssemblySerde::deserialize(deserializer)?;

        match RotAssembly::with_tolerance(
            de.core,
            de.winding,
            de.surface_magnet_assembly,
            de.sleeve,
            de.epsilon,
            de.max_relative,
        ) {
            Ok(mut assembly) => {
                assembly
                    .set_core_air_gap(de.core_air_gap)
                    .map_err(serde::de::Error::custom)?;
                assembly
                    .set_effective_air_gap(de.effective_air_gap)
                    .map_err(serde::de::Error::custom)?;

                if let Some(enable) = de.enable_caching {
                    assembly.enable_caching(enable);
                }

                assembly.set_is_stator(de.is_stator);

                Ok(assembly)
            }
            Err(err) => Err(serde::de::Error::custom(err)),
        }
    }
}

pub(crate) fn air_gap_radius(
    core: &RotCore,
    surface_magnet_assembly: Option<&MagnetAssembly>,
    sleeve: Option<&SleeveDef>,
) -> Length {
    let sleeve_thickness = sleeve
        .as_ref()
        .map(|sleeve| sleeve.thickness())
        .unwrap_or(Length::new::<meter>(0.0));

    let magnet_thickness = Length::new::<meter>(
        surface_magnet_assembly
            .as_ref()
            .map(|ma| ma.magnet().shape().bounding_box().ymax())
            .unwrap_or_default(),
    );
    if core.is_outer() {
        return core.air_gap_radius() - sleeve_thickness - magnet_thickness;
    } else {
        return core.air_gap_radius() + sleeve_thickness + magnet_thickness;
    }
}
