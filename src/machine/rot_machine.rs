//! This module provides [`RotMachine`] - a rotary electric machine (motor or
//! generator). See [crate::machine] for details.

use compare_variables::compare_variables;
use stem_winding::prelude::*;

use crate::{
    assembly::{AssemblyExt, RotAssembly},
    error::Error,
    machine::{MachineConstCache, MachineExt},
};

#[cfg(feature = "caching")]
use super::MachineMapCache;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg(feature = "serde")]
use serde_mosaic::DatabaseEntry;

/**

Definition of the individual core: See [`RotCore`] documentation

*/
#[doc = ""]
#[cfg_attr(feature = "doc-images", doc = "![Rotary machine][rotary_machine_defs]")]
#[cfg_attr(
    feature = "doc-images",
    embed_doc_image::embed_doc_image("rotary_machine_defs", "docs/img/rotary_machine_defs.svg")
)]
#[cfg_attr(
    not(feature = "doc-images"),
    doc = "**Doc images not enabled**. Compile docs with
    `cargo doc --features 'doc-images'` and Rust version >= 1.54."
)]
/**

*/
#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct RotMachine {
    name: String,
    stator: RotAssembly,
    rotor: RotAssembly,
    #[cfg_attr(feature = "serde", serde(skip))]
    const_cache: MachineConstCache,
    #[cfg_attr(feature = "serde", serde(skip))]
    #[cfg(feature = "caching")]
    map_cache: Option<MachineMapCache>,
}

#[cfg(feature = "serde")]
#[typetag::serde]
impl DatabaseEntry for RotMachine {
    fn name(&self) -> &std::ffi::OsStr {
        self.name.as_ref()
    }
}

impl RotMachine {
    pub fn new(name: String, stator: RotAssembly, rotor: RotAssembly) -> Result<Self, Error> {
        if stator.is_outer() && rotor.is_outer() {
            return Err(Error::TwoOuterAssemblies);
        }
        if !stator.is_outer() && !rotor.is_outer() {
            return Err(Error::TwoInnerAssemblies);
        }

        // Both components may be skewed (skew angle != 0), but if one component is
        // staggered, the other must not be skewed.
        if stator.core().num_segments() > 0 && rotor.core().skew_angle() != 0.0 {
            return Err(Error::StatorSegmentedRotorSkewed);
        }
        if rotor.core().num_segments() > 1 && stator.core().skew_angle() != 0.0 {
            return Err(Error::RotorSegmentedStatorSkewed);
        }

        // Check if the number of pole pairs of stator and rotor are identical
        let stator_pole_pairs = stator.pole_pairs().get();
        let rotor_pole_pairs = rotor.pole_pairs().get();
        compare_variables!(stator_pole_pairs == rotor_pole_pairs)?;

        // Check if stator and rotor are intersecting
        let zero_length = Length::new::<meter>(0.0);
        let geometric_air_gap = (stator.air_gap_radius() - rotor.air_gap_radius()).abs();
        compare_variables!(zero_length < geometric_air_gap)?;

        let core_air_gap = (stator.core().air_gap_radius() - rotor.core().air_gap_radius()).abs();

        let const_cache = MachineConstCache::new(geometric_air_gap);

        let mut motor = Self {
            name,
            stator,
            rotor,
            const_cache,
            #[cfg(feature = "caching")]
            map_cache: None,
        };

        motor.stator.set_is_stator(true);
        motor.rotor.set_is_stator(false);

        // Calculate the effective air gap and set it for stator and rotor
        motor.stator.set_core_air_gap(core_air_gap)?;
        motor.rotor.set_core_air_gap(core_air_gap)?;

        let effective_air_gap =
            core_air_gap * motor.stator.carter_factor() * motor.rotor.carter_factor();
        motor.stator.set_effective_air_gap(effective_air_gap)?;
        motor.rotor.set_effective_air_gap(effective_air_gap)?;

        return Ok(motor);
    }

    /// Enables / disables caching.
    ///
    /// This function enables / disables caching for some [`MachineExt`] methods
    /// like [`MachineExt::skew_factor`]. See the
    /// [module-level documentation](crate::machine) for details.
    ///
    /// Furthermore, this also enables / disables caching for both stator and
    /// rotor. The [assembly module](crate::assembly) has further information.
    ///
    /// Only available if the `caching` feature is enabled.
    #[cfg(feature = "caching")]
    pub fn enable_caching(&mut self, enable: bool) {
        if enable {
            self.map_cache = Some(MachineMapCache::new());
        } else {
            self.map_cache = None;
        }
        self.stator.enable_caching(enable);
        self.rotor.enable_caching(enable);
    }

    /// Sets a new [`name`](MachineExt::name) for the machine.
    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }

    /// Calculate the mean air gap radius from the magnetic air gap.
    pub fn mean_air_gap_radius(&self) -> Length {
        return 0.5 * (self.stator().air_gap_radius() + self.rotor().air_gap_radius());
    }

    pub fn angular_velocity(
        &self,
        stator_frequency: Frequency,
        rotor_frequency: Frequency,
    ) -> AngularVelocity {
        // Ignore frequencies where the corresponding component has no winding.
        let ks = self.stator().winding().is_some() as i32 as f64;
        let kr = self.rotor().winding().is_some() as i32 as f64;

        let mechanical_frequency =
            (stator_frequency * ks - rotor_frequency * kr) / f64::from(self.pole_pairs().get());
        return (std::f64::consts::TAU * mechanical_frequency).into();
    }

    pub fn inertia(&self) -> VarQuantity<MomentOfInertia> {
        self.rotor().inertia()
    }
}

impl planar_geo::prelude::ToBoundingBox for RotMachine {
    fn bounding_box(&self) -> planar_geo::prelude::BoundingBox {
        if self.stator.is_outer() {
            self.stator.bounding_box()
        } else {
            self.rotor.bounding_box()
        }
    }
}

impl MachineExt for RotMachine {
    type Assembly<'a> = &'a RotAssembly;

    fn name(&self) -> &str {
        return &self.name;
    }

    fn stator(&self) -> Self::Assembly<'_> {
        &self.stator
    }

    fn rotor(&self) -> Self::Assembly<'_> {
        &self.rotor
    }

    /// Calculate the geometrical air gap (the actual "free" space between the
    /// two components)
    fn geometric_air_gap(&self) -> Length {
        self.const_cache.geometric_air_gap
    }

    /// Calculate the magnetic air gap radius, i.e. the distance between the
    /// stator and the rotor core.
    fn core_air_gap(&self) -> Length {
        self.stator().core_air_gap()
    }

    /// Calculate the magnetically effective air gap (with consideration of the
    /// Carter factor).
    fn effective_air_gap(&self) -> Length {
        self.stator().effective_air_gap()
    }

    fn lin_or_rot_velocity(
        &self,
        stator_frequency: Frequency,
        rotor_frequency: Frequency,
    ) -> super::LinOrRotVelocity {
        return self
            .angular_velocity(stator_frequency, rotor_frequency)
            .into();
    }

    fn skew_factor(&self, spatial_order: SpatialOrder) -> f64 {
        let calculate = || {
            skew_factor(
                self.skew_angle(),
                self.stator().core().num_segments() + self.rotor().core().num_segments(),
                self.pole_pairs(),
                spatial_order,
            )
        };

        #[cfg(feature = "caching")]
        {
            let key = spatial_order;
            crate::cached(
                key,
                self.map_cache.as_ref(),
                |cache, key| cache.skew_factor.get(key),
                |cache, key, value| cache.skew_factor.insert(key, value),
                calculate,
            )
        }
        #[cfg(not(feature = "caching"))]
        {
            calculate()
        }
    }

    fn as_machine_ref(&self) -> super::MachineRef<'_> {
        super::MachineRef::Rot(self)
    }
}

impl crate::private::Sealed for RotMachine {}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for RotMachine {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(rename = "RotMachine")]
        struct RotMachineSerde {
            name: String,
            stator: RotAssembly,
            rotor: RotAssembly,
        }

        let m = RotMachineSerde::deserialize(deserializer)?;

        Self::new(m.name, m.stator, m.rotor).map_err(serde::de::Error::custom)
    }
}
