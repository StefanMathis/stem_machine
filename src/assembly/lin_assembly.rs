use std::num::NonZeroU16;

use compare_variables::{Comparison, compare_variables};
use stem_winding::prelude::*;

use super::{AssemblyConstCache, AssemblyExt, Sleeve, SleeveDef};
use crate::error::Error;

#[cfg(feature = "caching")]
use super::AssemblyMapCache;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct LinAssembly {
    core: LinCore,
    winding: Option<Box<dyn Winding>>,
    surface_magnet_assembly: Option<MagnetAssembly>,
    #[cfg_attr(feature = "serde", serde(default))]
    sleeve: Option<SleeveDef>,
    #[cfg_attr(feature = "serde", serde(skip))]
    const_cache: AssemblyConstCache,
    #[cfg_attr(feature = "serde", serde(skip))]
    #[cfg(feature = "caching")]
    map_cache: Option<AssemblyMapCache>,
}

impl LinAssembly {
    pub fn new(
        core: LinCore,
        winding: Option<Box<dyn Winding>>,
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
        core: LinCore,
        winding: Option<Box<dyn Winding>>,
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
            winding.as_ref(),
            surface_magnet_assembly.as_ref(),
        );

        return Ok(Self {
            core,
            winding,
            surface_magnet_assembly,
            sleeve,
            const_cache,
            map_cache: None,
        });
    }

    pub fn set_caching(&mut self, enable: bool) {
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

        // Setting a new air gap invalidates the cache
        self.set_caching(false);

        Ok(())
    }

    pub fn set_effective_air_gap(
        &mut self,
        effective_air_gap: Length,
    ) -> Result<(), Comparison<Length>> {
        let zero = Length::new::<meter>(0.0);
        compare_variables!(effective_air_gap >= zero)?;
        self.const_cache.effective_air_gap = effective_air_gap;

        // Setting a new air gap invalidates the cache
        self.set_caching(false);

        Ok(())
    }
}

impl crate::private::Sealed for LinAssembly {}

impl super::AssemblyExt for LinAssembly {
    fn core<'core>(&'core self) -> CoreRef<'core> {
        self.core.as_core_ref()
    }

    fn winding(&self) -> Option<&dyn Winding> {
        self.winding.as_ref().map(|w| &**w)
    }

    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly> {
        self.surface_magnet_assembly.as_ref()
    }

    fn sleeve<'a>(&'a self) -> Option<super::Sleeve<'a>> {
        self.sleeve
            .as_ref()
            .map(|s| Sleeve::new(s, self.core(), self.surface_magnet_assembly()))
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

    fn wire_mass(&self) -> &VarQuantity<Mass> {
        &self.const_cache.wire_mass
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
                let key = super::PhaseSpatialOrderKey {
                    phase,
                    spatial_order,
                };

                let calculate = || {
                    wdg.flux_linkage_per_air_gap_flux_density(
                        self.core(),
                        phase,
                        spatial_order,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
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
                let key = phase.get();
                let calculate = || {
                    stem_winding::winding::current_to_electric_loading_conversion_factor(
                        wdg.series_turns_per_phase_float(phase),
                        wdg.phases().get(),
                        self.core().air_gap_length(),
                    )
                };

                #[cfg(feature = "caching")]
                {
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
        let key = spatial_order;
        let calculate = || self.core().slot_opening_factor(spatial_order);

        #[cfg(feature = "caching")]
        {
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
                let key = super::PhaseSpatialOrderKey {
                    phase,
                    spatial_order,
                };
                let calculate = || {
                    wdg.effective_winding_factor(
                        self.core(),
                        phase,
                        spatial_order,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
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
                let key = phase.get();
                let calculate = || wdg.resistance(self.core(), phase);

                #[cfg(feature = "caching")]
                {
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
                let key = super::PhaseSpatialOrderKey {
                    phase,
                    spatial_order,
                };
                let calculate = || {
                    wdg.main_inductance(self.core(), phase, spatial_order, self.effective_air_gap())
                };

                #[cfg(feature = "caching")]
                {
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

    fn air_gap_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        self.winding()
            .map(|wdg| {
                let key = super::PhaseSpatialOrderKey {
                    phase,
                    spatial_order,
                };
                let calculate = || {
                    wdg.air_gap_leakage_inductance(
                        self.core(),
                        phase,
                        spatial_order,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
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

    fn end_winding_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        self.winding()
            .map(|wdg| {
                let key = super::PhaseSpatialOrderKey {
                    phase,
                    spatial_order,
                };
                let calculate = || {
                    wdg.end_winding_leakage_inductance(
                        self.core(),
                        phase,
                        spatial_order,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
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

    fn slot_leakage_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        self.winding()
            .map(|wdg| {
                let key = super::PhaseSpatialOrderKey {
                    phase,
                    spatial_order,
                };
                let calculate = || {
                    wdg.slot_leakage_inductance(
                        self.core(),
                        phase,
                        spatial_order,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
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
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for LinAssembly {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        fn default_epsilon() -> f64 {
            planar_geo::DEFAULT_EPSILON
        }

        fn default_max_relative() -> f64 {
            planar_geo::DEFAULT_MAX_RELATIVE
        }

        #[derive(Deserialize)]
        pub struct LinAssemblyDe {
            core: LinCore,
            #[serde(default)]
            winding: Option<Box<dyn Winding>>,
            #[serde(default)]
            surface_magnet_assembly: Option<MagnetAssembly>,
            #[serde(default)]
            sleeve: Option<SleeveDef>,
            #[serde(default = "default_epsilon")]
            epsilon: f64,
            #[serde(default = "default_max_relative")]
            max_relative: f64,
        }

        let de = LinAssemblyDe::deserialize(deserializer)?;
        LinAssembly::with_tolerance(
            de.core,
            de.winding,
            de.surface_magnet_assembly,
            de.sleeve,
            de.epsilon,
            de.max_relative,
        )
        .map_err(serde::de::Error::custom)
    }
}
