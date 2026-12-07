//! This module provides [`LinMachine`] - a linear electric machine (motor or
//! generator). See [crate::machine] for details.

use compare_variables::{Comparison, compare_variables};
use stem_winding::prelude::*;

use crate::{
    assembly::{AssemblyExt, LinAssembly},
    error::Error,
    machine::{MachineConstCache, MachineExt},
    private,
};

use planar_geo::prelude::ToBoundingBox;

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
#[cfg_attr(feature = "doc-images", doc = "![Linear machine][linear_machine_defs]")]
#[cfg_attr(
    feature = "doc-images",
    embed_doc_image::embed_doc_image("linear_machine_defs", "docs/img/linear_machine_defs.svg")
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
pub struct LinMachine {
    name: String,
    stator: LinAssembly,
    rotor: LinAssembly,
    #[cfg_attr(feature = "serde", serde(skip))]
    const_cache: MachineConstCache,
    #[cfg_attr(feature = "serde", serde(skip))]
    #[cfg(feature = "caching")]
    map_cache: Option<MachineMapCache>,
}

#[cfg(feature = "serde")]
#[typetag::serde]
impl DatabaseEntry for LinMachine {
    fn name(&self) -> &std::ffi::OsStr {
        self.name.as_ref()
    }
}

impl LinMachine {
    pub fn new(
        name: String,
        stator: LinAssembly,
        rotor: LinAssembly,
        geometric_air_gap: Length,
    ) -> Result<Self, Error> {
        // Check if the stator has a winding
        if stator.winding().is_none() {
            return Err(Error::StatorHasNoWinding);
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
        compare_variables!(zero_length < geometric_air_gap)?;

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
        air_gaps(&mut motor.stator, &mut motor.rotor, geometric_air_gap)?;
        return Ok(motor);
    }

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

    pub fn linear_velocity(
        &self,
        stator_frequency: Frequency,
        rotor_frequency: Frequency,
    ) -> Velocity {
        // Ignore frequencies where the corresponding component has no winding.
        let ks = self.stator().winding().is_some() as i32 as f64;
        let kr = self.rotor().winding().is_some() as i32 as f64;

        let mechanical_frequency =
            (stator_frequency * ks - rotor_frequency * kr) / f64::from(self.pole_pairs().get());
        return self.stator().core().width() * mechanical_frequency;
    }

    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }

    pub fn set_geometric_air_gap(
        &mut self,
        geometric_air_gap: Length,
    ) -> Result<(), Comparison<Length>> {
        let zero_length = Length::new::<meter>(0.0);
        compare_variables!(geometric_air_gap > zero_length)?;

        let old_core_air_gap = self.stator.core_air_gap();
        let old_effective_air_gap = self.stator.effective_air_gap();

        match air_gaps(&mut self.stator, &mut self.rotor, geometric_air_gap) {
            Ok(_) => {
                self.const_cache.geometric_air_gap = geometric_air_gap;
                Ok(())
            }
            Err(err) => {
                self.stator.set_core_air_gap(old_core_air_gap)?;
                self.rotor.set_core_air_gap(old_core_air_gap)?;

                self.stator.set_effective_air_gap(old_effective_air_gap)?;
                self.rotor.set_effective_air_gap(old_effective_air_gap)?;
                Err(err)
            }
        }
    }
}

/// Returns `[core_air_gap, effective_air_gap]`.
fn air_gaps(
    stator: &mut LinAssembly,
    rotor: &mut LinAssembly,
    geometric_air_gap: Length,
) -> Result<(), Comparison<Length>> {
    let stator_offset = {
        let sleeve_thickness = stator
            .sleeve()
            .map(|sleeve| sleeve.thickness())
            .unwrap_or(Length::new::<meter>(0.0));

        let magnet_thickness = Length::new::<meter>(
            stator
                .surface_magnet_assembly()
                .as_ref()
                .map(|ma| ma.magnet().shape().bounding_box().ymax())
                .unwrap_or_default(),
        );
        sleeve_thickness + magnet_thickness
    };

    let rotor_offset = {
        let sleeve_thickness = rotor
            .sleeve()
            .map(|sleeve| sleeve.thickness())
            .unwrap_or(Length::new::<meter>(0.0));

        let magnet_thickness = Length::new::<meter>(
            rotor
                .surface_magnet_assembly()
                .as_ref()
                .map(|ma| ma.magnet().shape().bounding_box().ymax())
                .unwrap_or_default(),
        );
        sleeve_thickness + magnet_thickness
    };

    let core_air_gap = geometric_air_gap + stator_offset + rotor_offset;

    stator.set_core_air_gap(core_air_gap)?;
    rotor.set_core_air_gap(core_air_gap)?;

    let effective_air_gap = core_air_gap * stator.carter_factor() * rotor.carter_factor();

    stator.set_effective_air_gap(effective_air_gap)?;
    rotor.set_effective_air_gap(effective_air_gap)?;

    Ok(())
}

impl planar_geo::prelude::ToBoundingBox for LinMachine {
    fn bounding_box(&self) -> planar_geo::prelude::BoundingBox {
        self.stator.bounding_box().union(&self.rotor.bounding_box())
    }
}

impl MachineExt for LinMachine {
    type Assembly<'a> = &'a LinAssembly;

    fn name(&self) -> &str {
        return &self.name;
    }

    fn stator(&self) -> Self::Assembly<'_> {
        &self.stator
    }

    fn rotor(&self) -> Self::Assembly<'_> {
        &self.rotor
    }

    fn lin_or_rot_velocity(
        &self,
        stator_frequency: Frequency,
        rotor_frequency: Frequency,
    ) -> super::LinOrRotVelocity {
        return self
            .linear_velocity(stator_frequency, rotor_frequency)
            .into();
    }

    fn geometric_air_gap(&self) -> Length {
        self.const_cache.geometric_air_gap
    }

    fn skew_factor(&self, spatial_order: SpatialOrder) -> f64 {
        let calculate = || {
            let num_segments_stator = match self.stator().core().as_core_ref() {
                CoreRef::Lin(c) => c.num_segments(),
                CoreRef::Rot(c) => c.num_segments(),
            };
            let num_segments_rotor = match self.rotor().core().as_core_ref() {
                CoreRef::Lin(c) => c.num_segments(),
                CoreRef::Rot(c) => c.num_segments(),
            };
            skew_factor(
                self.skew_angle(),
                num_segments_stator + num_segments_rotor,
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
        super::MachineRef::Lin(self)
    }
}

impl private::Sealed for LinMachine {}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for LinMachine {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(rename = "LinMachine")]
        struct LinMachineSerde {
            name: String,
            stator: LinAssembly,
            rotor: LinAssembly,
            geometric_air_gap: Length,
        }

        let m = LinMachineSerde::deserialize(deserializer)?;

        Self::new(m.name, m.stator, m.rotor, m.geometric_air_gap).map_err(serde::de::Error::custom)
    }
}
