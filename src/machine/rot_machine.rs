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
A rotary electric machine composed of two [`RotAssembly`]s, one acting as
[`stator`](MachineExt::stator) and the other as [`rotor`](MachineExt::rotor).

This machine type creates a torque, resulting in a rotary movement of the rotor
around the common axis of rotation of the stator and rotor cores. The following
image shows a rotary machine with a 36-slot, 4-pole single-layer distributed
winding in the stator and a flux barrier with interior magnets in the rotor
core.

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

use approxim::assert_abs_diff_eq;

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

assert_abs_diff_eq!(machine.core_air_gap().get::<millimeter>(), 2.0, epsilon = 1e-3);
assert_abs_diff_eq!(machine.geometric_air_gap().get::<millimeter>(), 2.0, epsilon = 1e-3);
assert_abs_diff_eq!(machine.effective_air_gap().get::<millimeter>(), 2.0, epsilon = 1e-3);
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
    /**
    Constructs a new [`RotMachine`].

    The following invariants must be upheld:
    - The number of [`pole_pairs`](AssemblyExt::pole_pairs) of `stator` and
      `rotor` must be equal.
    - One of `stator` and `rotor` must be an outer assembly (see
      [`RotAssembly::is_outer`]), the other one must be an inner assembly.
    - The [`geometric_air_gap`](MachineExt::geometric_air_gap) must be larger
      than zero. This means that the
      [`air_gap_radius`](RotAssembly::air_gap_radius) of the outer assembly must
      be larger than the [`air_gap_radius`](RotAssembly::air_gap_radius) of the
      inner assembly.
    - If either stator or rotor core is staggered ([`CoreExt::num_segments`]
      larger than 1), the other assembly must not be skewed (its
      [`CoreExt::skew_angle`] must be zero).

    During construction, the roles of stator and rotor are assigned to the
    assemblies using [`RotAssembly::set_is_stator`]:

    ```ignore
    stator.set_is_stator(true);
    rotor.set_is_stator(false);
    ```

    This constructor is used by the [`TryFrom<RotMachineBuilder>`]
    implementation of [`RotMachine`].

    The `name` parameter is used by [`MachineExt::name`].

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

    let stator = RotAssembly::new(stator_core, None, None, None).expect("valid assembly");
    let rotor = RotAssembly::new(rotor_core, None, None, None).expect("valid assembly");
    let machine = RotMachine::new("Rotary machine".into(), stator, rotor).expect("valid machine");

    assert_abs_diff_eq!(machine.core_air_gap().get::<millimeter>(), 2.0, epsilon = 1e-6);
    assert_abs_diff_eq!(machine.geometric_air_gap().get::<millimeter>(), 2.0, epsilon = 1e-6);
    assert_abs_diff_eq!(machine.effective_air_gap().get::<millimeter>(), 2.0, epsilon = 1e-6);

    // Bounding box equals that of the stator.
    assert_abs_diff_eq!(machine.bounding_box().width(), 0.16, epsilon = 1e-6);
    assert_abs_diff_eq!(machine.bounding_box().height(), 0.16, epsilon = 1e-6);
    ```
     */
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
        let (outer, inner) = if stator.is_outer() {
            (&stator, &rotor)
        } else {
            (&rotor, &stator)
        };
        let geometric_air_gap = outer.air_gap_radius() - inner.air_gap_radius();
        compare_variables!(zero_length < geometric_air_gap)?;

        let core_air_gap = outer.core().air_gap_radius() - inner.core().air_gap_radius();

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

        Ok(motor)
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
        0.5 * (self.stator().air_gap_radius() + self.rotor().air_gap_radius())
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
        &self.name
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
documentation of that method. A [`RotMachine`] can also be converted back
into a builder infallibly with [`From`] / [`Into`].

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

assert_abs_diff_eq!(machine.core_air_gap().get::<millimeter>(), 2.0, epsilon = 1e-6);
assert_abs_diff_eq!(machine.geometric_air_gap().get::<millimeter>(), 2.0, epsilon = 1e-6);
assert_abs_diff_eq!(machine.effective_air_gap().get::<millimeter>(), 2.0, epsilon = 1e-6);

// Bounding box equals that of the stator.
assert_abs_diff_eq!(machine.bounding_box().width(), 0.16, epsilon = 1e-6);
assert_abs_diff_eq!(machine.bounding_box().height(), 0.16, epsilon = 1e-6);
```
 */
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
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
