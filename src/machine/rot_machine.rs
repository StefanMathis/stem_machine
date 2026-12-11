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
A rotary electric machine assembled of two [`RotAssembly`]s, one acting as
[`stator`](MachineExt::stator) and the other as [`rotor`](MachineExt::rotor).

TODO
This machine type creates a linear force, resulting in a linear movement between
stator and rotor. The following image shows a linear machine with a
12-slots / 10-pole double-layer tooth coil winding in the stator and surface
magnets on the rotor. Both rotor and stator are shielded by
[`Sleeve`](crate::assembly::Sleeve)s against the air gap.
END TODO

*/
#[doc = ""]
#[cfg_attr(feature = "doc-images", doc = "![Rotary machine][rot_machine]")]
#[cfg_attr(
    feature = "doc-images",
    embed_doc_image::embed_doc_image("rot_machine", "docs/img/rot_machine.svg")
)]
#[cfg_attr(
    not(feature = "doc-images"),
    doc = "**Doc images not enabled**. Compile docs with
    `cargo doc --features 'doc-images'` and Rust version >= 1.54."
)]
/**

_This image was created with examples/plot.rs, function plot_rot_machine._

The [`RotAssembly`] docstring contains further information about the coordinate
systems and reference axes used in a [`RotAssembly`].

# Construction

A [`RotMachine`] can be either created from a [`RotMachineBuilder`] or with the
[`new`](RotMachine::new) method. See the documentation of these items for
examples.

# Serialization and deserialization

This struct can be directly deserialized from the serialized form of a
[`RotMachineBuilder`]. Likewise, serializing a [`RotMachine`] returns the
serialized form of a [`RotMachineBuilder`].

```
# #[cfg(all(feature = "serde", feature = "caching"))]
# {
use std::{num::NonZeroU16, sync::Arc};
use serde_yaml;

use stem_machine::prelude::*;

let str = indoc::indoc! {"
name: Rotary motor
stator:
    core:
        air_gap_radius: 52.0 mm
        yoke_radius: 80.0 mm
        axial_length: 100 mm
        axial_coil_overhang: 0 mm
        skew_angle: 0
        iron_fill_factor: 1
        material:
            name: lamination
            relative_permeability: 6000
        pole_pairs: 2
        air_gap:
            PlainAirGap:
                air_gap_winding_height: 0 mm
                winding_coverage: 0
                num_segments: 1
                starts_in_slot_middle: true
                slots: 0
rotor:
    core:
        air_gap_radius: 50.0 mm
        yoke_radius: 20.0 mm
        axial_length: 100 mm
        axial_coil_overhang: 0 mm
        skew_angle: 0
        iron_fill_factor: 1
        material:
            name: lamination
            relative_permeability: 6000
        pole_pairs: 2
        air_gap:
            PlainAirGap:
                air_gap_winding_height: 0 mm
                winding_coverage: 0
                num_segments: 1
                starts_in_slot_middle: true
                slots: 0
"};

let machine: RotMachine = serde_yaml::from_str(&str).expect("valid input");

assert_eq!(machine.core_air_gap().get::<millimeter>(), 8.0);
assert_eq!(machine.geometric_air_gap().get::<millimeter>(), 8.0);
assert_eq!(machine.effective_air_gap().get::<millimeter>(), 8.0);
# }
```
*/
#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(try_from = "RotMachineBuilder"))]
#[cfg_attr(feature = "serde", serde(into = "RotMachineBuilder"))]
pub struct RotMachine {
    name: String,
    stator: RotAssembly,
    rotor: RotAssembly,
    const_cache: MachineConstCache,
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

    /// Returns the mean geometric air gap radius.
    ///
    /// This is the mean value of the [`RotAssembly::air_gap_radius`] for stator
    /// and rotor.
    pub fn mean_air_gap_radius(&self) -> Length {
        return 0.5 * (self.stator().air_gap_radius() + self.rotor().air_gap_radius());
    }

    /// Returns the angular velocity for the given stator and rotor fundamental
    /// current frequencies.
    ///
    /// In [\[1\]](#angular_velocity_1), the following relationship between the
    /// stator and rotor current frequencies `fs` and `fr` for the fundamental
    /// [`pole_pairs`](MachineExt::pole_pairs) number `p` is given:
    ///
    /// `2π * fr = 2π * fs (1 - p (1 - s))` [\[1\]](#angular_velocity_1), eq.
    /// (2.63)
    ///
    /// This equation can be rewritten as:
    ///
    /// `2π * (fs - fr) / p = 2π * fs * (1 - s)`
    ///
    /// The term `2π * fs * (1 - s)` is the rotor mechanical angular rotating
    /// frequency / velocity `2π * fm`, see [\[1\]](#angular_velocity_1), p. 91.
    /// Therefore, the equation can be simplified to:
    ///
    /// `2π * fm = 2π * (fs - fr) / p`
    ///
    /// If there is no winding in stator or rotor, the corresponding frequency
    /// is set to zero.
    ///
    /// # Literature
    /// <a id="angular_velocity_1">\[1\]</a>
    /// Pyrhönen, J., Jokinen, T., Hrabovcová, V.: Design of rotating electrical
    /// machines, 1st edition, John Wiley & Sons, 2008
    ///
    /// # Examples
    ///
    /// ```
    /// use std::{num::NonZeroU16, sync::Arc};
    ///
    /// use approxim::assert_abs_diff_eq;
    ///
    /// use stem_machine::prelude::*;
    ///
    /// let core = RotCore::new(RotCoreBuilder {
    ///     axial_length: Length::new::<millimeter>(100.0),
    ///     axial_coil_overhang: Length::new::<millimeter>(0.0),
    ///     skew_angle: 0.0,
    ///     iron_fill_factor: 0.95,
    ///     material: Arc::new(Material::default()),
    ///     pole_pairs: NonZeroU16::new(2).expect("not zero"),
    ///     air_gap: Box::new(PlainAirGap {
    ///         air_gap_winding_height: Length::new::<millimeter>(1.0),
    ///         num_segments: 0,
    ///         winding_coverage: 0.5,
    ///         starts_in_slot_middle: true,
    ///         slots: 12,
    ///     }),
    ///     flux_barrier: None,
    ///     height: Length::new::<millimeter>(20.0),
    ///     width: Length::new::<millimeter>(200.0),
    /// })
    /// .expect("valid core");
    /// let winding = DistributedWinding::new(DistributedMinimalBuilder {
    ///     slots: NonZeroU16::new(12).expect("not zero"),
    ///     pole_pairs: NonZeroU16::new(2).expect("not zero"),
    ///     phases: NonZeroU16::new(3).expect("not zero"),
    ///     layers: NonZeroU16::new(1).expect("not zero"),
    ///     winding_table_constructor: WindingTableConstructor::Tingley,
    ///     coil_throw_reduction: 0,
    ///     zone_shift: 0,
    /// }).expect("valid winding");
    ///
    /// let mut machine = RotMachine::new(
    ///     "Rotear machine".into(),
    ///     RotAssembly::new(core.clone(), Some(Arc::new(winding.clone())), None, None).expect("valid assembly"),
    ///     RotAssembly::new(core, Some(Arc::new(winding)), None, None).expect("valid assembly"),
    /// ).expect("valid machine");
    ///
    /// // Rotor frequency is 10 % of the stator frequency (slip of 0.1):
    /// let velo = machine.linear_velocity(Frequency::new::<hertz>(50.0), Frequency::new::<hertz>(5.0));
    ///
    /// assert_abs_diff_eq!(velo.get::<meter_per_second>(), 4.5, epsilon = 1e-3);
    /// ```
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

    /// Returns the moment of inertia of the motor.
    ///
    /// This value is equal to the [`RotAssembly::inertia`] value of the
    /// [`rotor`](MachineExt::rotor).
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

    fn geometric_air_gap(&self) -> Length {
        self.const_cache.geometric_air_gap
    }

    fn core_air_gap(&self) -> Length {
        self.stator().core_air_gap()
    }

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

/**
A builder struct for a [`RotMachine`].

This struct can be (fallibly) converted into a [`RotMachine`] via its
[`TryFrom`] / [`TryInto`] implementation. The conversion uses
[`RotMachine::new`] and can fail for the reasons outlined in the
documentation of that method. A [`RotMachine`] can also infallibly converted
back into a builder with [`From`] / [`Into`].

This struct is also used as an intermediate step during serialization /
deserialization of a [`RotMachine`]: The data is first deserialized into a
[`RotMachineBuilder`], which is then converted into a [`RotMachine`].
Likewise, serializing a [`RotMachine`] means converting it into a
[`RotMachineBuilder`] and then serializing the builder. The name of the
serialized struct is still "RotMachine"!

# Examples

```
use std::{num::NonZeroU16, sync::Arc};

use approxim::assert_abs_diff_eq;

use stem_machine::prelude::*;

let stator_core = RotCore::new(RotCoreBuilder {
    axial_length: Length::new::<millimeter>(100.0),
    axial_coil_overhang: Length::new::<millimeter>(0.0),
    skew_angle: 0.0,
    iron_fill_factor: 0.95,
    material: Arc::new(Material::default()),
    pole_pairs: NonZeroU16::new(1).expect("not zero"),
    air_gap: Box::new(PlainAirGap::with_num_segments(0)),
    flux_barrier: None,
    air_gap_radius: Length::new::<millimeter>(52.0),
    yoke_radius: Length::new::<millimeter>(80.0),
})
.expect("valid core");

let rotor_core = RotCore::new(RotCoreBuilder {
    axial_length: Length::new::<millimeter>(100.0),
    axial_coil_overhang: Length::new::<millimeter>(0.0),
    skew_angle: 0.0,
    iron_fill_factor: 0.95,
    material: Arc::new(Material::default()),
    pole_pairs: NonZeroU16::new(1).expect("not zero"),
    air_gap: Box::new(PlainAirGap::with_num_segments(0)),
    flux_barrier: None,
    air_gap_radius: Length::new::<millimeter>(50.0),
    yoke_radius: Length::new::<millimeter>(20.0),
})
.expect("valid core");

let builder = RotMachineBuilder{
    name: "Rotary machine".into(),
    stator: RotAssembly::new(stator_core, None, None, None).expect("valid assembly"),
    rotor: RotAssembly::new(rotor_core, None, None, None).expect("valid assembly"),
};
let machine = RotMachine::try_from(builder).expect("valid machine");

assert_eq!(machine.core_air_gap().get::<millimeter>(), 8.0);
assert_eq!(machine.geometric_air_gap().get::<millimeter>(), 8.0);
assert_eq!(machine.effective_air_gap().get::<millimeter>(), 8.0);

// Bounding box equals that of the stator.
assert_abs_diff_eq!(machine.bounding_box().width(), 0.08, epsilon = 1e-6);
assert_abs_diff_eq!(machine.bounding_box().height(), 0.08, epsilon = 1e-6);
```
 */
#[derive(Serialize, Deserialize)]
pub struct RotMachineBuilder {
    /// The [`name`](MachineExt::name) of the machine.
    pub name: String,
    /// The [`stator`](MachineExt::stator) of the machine.
    pub stator: RotAssembly,
    /// The [`rotor`](MachineExt::stator) of the machine.
    pub rotor: RotAssembly,
}

impl From<RotMachine> for RotMachineBuilder {
    fn from(value: RotMachine) -> Self {
        RotMachineBuilder {
            name: value.name,
            stator: value.stator,
            rotor: value.rotor,
        }
    }
}

impl TryFrom<RotMachineBuilder> for RotMachine {
    type Error = Error;

    fn try_from(value: RotMachineBuilder) -> Result<Self, Self::Error> {
        Self::new(value.name, value.stator, value.rotor)
    }
}
