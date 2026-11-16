use std::{f64::consts::PI, num::NonZeroU16};

use compare_variables::{Comparison, compare_variables};
use stem_winding::prelude::*;

use planar_geo::prelude::ToBoundingBox;

use super::{AssemblyConstCache, AssemblyExt, Sleeve, SleeveDef};
use crate::error::Error;

#[cfg(feature = "caching")]
use super::AssemblyMapCache;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct RotAssembly {
    core: RotCore,
    winding: Option<Box<dyn Winding>>,
    surface_magnet_assembly: Option<MagnetAssembly>,
    sleeve: Option<SleeveDef>,
    #[cfg_attr(feature = "serde", serde(skip))]
    const_cache: AssemblyConstCache,
    #[cfg_attr(feature = "serde", serde(skip))]
    #[cfg(feature = "caching")]
    map_cache: Option<AssemblyMapCache>,
}

impl RotAssembly {
    pub fn new(
        core: RotCore,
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
        core: RotCore,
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

    /// Return the core of the component.
    pub fn core_rot(&self) -> &RotCore {
        return &self.core;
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
        return self.core_rot().yoke_radius();
    }

    /// Return true if the component is an outer part of the motor motor.
    pub fn is_outer_part(&self) -> bool {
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
        if self.is_outer_part() {
            return self.air_gap_radius() - offset;
        } else {
            return self.air_gap_radius() + offset;
        }
    }

    // =========================================================================================

    /**
    Return the inertia of the component in kg * m^2. This is a simple approximation where the core is assumed to be a hollow cylinder.
     */
    pub fn inertia(&self) -> MomentOfInertia {
        use uom::typenum::P4;

        let core = self.core_rot();
        return 1.0 / 2.0
            * core.material().mass_density().eval(&[])
            * core.axial_length()
            * PI
            * (core.air_gap_radius().powi(P4::new()) - core.yoke_radius().powi(P4::new())).abs();
    }

    /**
    Return an approximation for the steady state torque in Nm which can be expected for a well designed electrical machine defined by `self`.
    This is no simulation value, but rather an empirical value as described in [MVP08], section 9.1. It can therefore be used to get a quick
    estimation of the machine capabilities for preliminary designs without creating and solving a machine model from the motor.

    # Arguments
    * `electric_loading`: Electric loading of the stator winding in A/m. If no value is given, a default value of 30.000 A/m is assumed,
    which is the lower value for indirect air cooling from [MVP08], table 9.1.4. This should be seen as a rather conservative assumption.
    * `air_gap_induction_amp`: Air gap induction amplitude in T. If no value is given, a default value of 1.0 T is assumed
     */
    pub fn steady_state_torque_approximation(
        &self,
        electric_current: Option<ElectricCurrent>,
        air_gap_induction_amp: Option<MagneticFluxDensity>,
    ) -> Torque {
        use uom::typenum::P2;

        let wdg = match self.winding.as_ref() {
            Some(wdg) => wdg,
            None => return Default::default(),
        };

        // Default values for the arguments
        let electric_loading = match electric_current {
            Some(val) => {
                let phases = wdg.phases().get();

                let sum_conversion_factor: ReciprocalLength = (1..(phases + 1))
                    .into_iter()
                    .map(|phase| {
                        self.current_to_electric_loading_conversion_factor(
                            phase.try_into().expect("not zero"),
                        )
                    })
                    .sum();
                val * sum_conversion_factor / f64::from(phases)
            }
            None => ElectricCurrent::new::<ampere>(30_000.0) / Length::new::<meter>(1.0),
        };
        let air_gap_induction_amp = match air_gap_induction_amp {
            Some(val) => val,
            None => MagneticFluxDensity::new::<tesla>(1.0),
        };

        let winding_factor = self.winding_factor(NonZeroU16::MIN, SpatialOrder::Electrical(1));

        // Assume power factor and efficiency to be 1 for simplicity.
        // Since the electric loading and the air gap induction are assumption anyway,
        // this is a sensible approximation. Then, eq. (9.1.10) can be applied
        // directly.
        let specific_torque = std::f64::consts::TAU / 60.0 * PI.powi(2) / std::f64::consts::SQRT_2
            * winding_factor
            * electric_loading
            * air_gap_induction_amp;

        // Eq. (9.1.1)
        return (specific_torque
            * 4.0
            * self.air_gap_radius().powi(P2::new())
            * self.core_rot().axial_length())
        .into();
    }
}

impl crate::private::Sealed for RotAssembly {}

impl super::AssemblyExt for RotAssembly {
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
impl<'de> Deserialize<'de> for RotAssembly {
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
        pub struct RotAssemblyDe {
            core: RotCore,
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

        let de = RotAssemblyDe::deserialize(deserializer)?;
        RotAssembly::with_tolerance(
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
