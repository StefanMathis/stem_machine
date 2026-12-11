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
A linear electric machine assembled of two [`LinAssembly`]s, one acting as
[`stator`](MachineExt::stator) and the other as [`rotor`](MachineExt::rotor).

This machine type creates a linear force, resulting in a linear movement between
stator and rotor. The following image shows a linear machine with a
12-slots / 10-pole double-layer tooth coil winding in the stator and surface
magnets on the rotor. Both rotor and stator are shielded by
[`Sleeve`](crate::assembly::Sleeve)s against the air gap.

*/
#[doc = ""]
#[cfg_attr(feature = "doc-images", doc = "![Linear machine][lin_machine]")]
#[cfg_attr(
    feature = "doc-images",
    embed_doc_image::embed_doc_image("lin_machine", "docs/img/lin_machine.svg")
)]
#[cfg_attr(
    not(feature = "doc-images"),
    doc = "**Doc images not enabled**. Compile docs with
    `cargo doc --features 'doc-images'` and Rust version >= 1.54."
)]
/**

_This image was created with examples/plot.rs, function plot_lin_machine._

The [`LinAssembly`] docstring contains further information about the coordinate
systems and reference axes used in a [`LinMachine`].

# Construction

A [`LinMachine`] can be either created from a [`LinMachineBuilder`] or with the
[`new`](LinMachine::new) method. See the documentation of these items for
examples.

# Serialization and deserialization

This struct can be directly deserialized from the serialized form of a
[`LinMachineBuilder`]. Likewise, serializing a [`LinMachine`] returns the
serialized form of a [`LinMachineBuilder`].

```
# #[cfg(all(feature = "serde", feature = "caching"))]
# {
use std::{num::NonZeroU16, sync::Arc};
use serde_yaml;

use stem_machine::prelude::*;

let str = indoc::indoc! {"
name: Linear motor
geometric_air_gap: 1 mm
stator:
    core:
        height: 20 mm
        width: 100 mm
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
        height: 20 mm
        width: 100 mm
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

let machine: LinMachine = serde_yaml::from_str(&str).expect("valid input");

assert_eq!(machine.core_air_gap().get::<millimeter>(), 1.0);
assert_eq!(machine.geometric_air_gap().get::<millimeter>(), 1.0);
assert_eq!(machine.effective_air_gap().get::<millimeter>(), 1.0);
# }
```
*/
#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(try_from = "LinMachineBuilder"))]
#[cfg_attr(feature = "serde", serde(into = "LinMachineBuilder"))]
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
    /**
    Constructs a new [`LinMachine`] where the `stator` and `rotor` are separated
    by the specified `geometric_air_gap`.

    The following invariants must be upheld:
    - The number of [`pole_pairs`](AssemblyExt::pole_pairs) of `stator` and
      `rotor` must be equal.
    - The `geometric_air_gap` must be larger than 0 m (otherwise, stator and
      rotor would collide).
    - If either stator or rotor core is staggered ([`CoreExt::num_segments`]
      larger than 1), the other assembly must not be skewed (its
      [`CoreExt::skew_angle`] must be zero).

    During construction, the roles of stator and rotor are assigned to the
    assemblies using [`LinAssembly::set_is_stator`]:

    ```ignore
    stator.set_is_stator(true);
    rotor.set_is_stator(false);
    ```

    This constructor is used by the [`TryFrom<LinMachineBuilder>`]
    implementation of [`LinMachine`].

    The `name` parameter is used by [`MachineExt::name`].

    # Examples

    ```
    use std::{num::NonZeroU16, sync::Arc};

    use stem_machine::prelude::*;

    let mut core_builder = LinCoreBuilder {
        axial_length: Length::new::<millimeter>(100.0),
        axial_coil_overhang: Length::new::<millimeter>(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: Arc::new(Material::default()),
        pole_pairs: NonZeroU16::new(1).expect("not zero"),
        air_gap: Box::new(PlainAirGap::with_num_segments(0)),
        flux_barrier: None,
        height: Length::new::<millimeter>(20.0),
        width: Length::new::<millimeter>(200.0),
    };
    let core = LinCore::new(core_builder.clone()).expect("valid core");

    // Same pole pair number of stator and rotor
    assert!(LinMachine::new(
        "Linear machine".into(),
        LinAssembly::new(core.clone(), None, None, None).expect("valid assembly"),
        LinAssembly::new(core.clone(), None, None, None).expect("valid assembly"),
        Length::new::<millimeter>(2.0)
    ).is_ok());

    // Different pole pair numbers
    core_builder.pole_pairs = NonZeroU16::new(2).expect("not zero");
    let rotor_core = LinCore::new(core_builder).expect("valid core");

    // Different pole pair number of stator and rotor
    assert!(LinMachine::new(
        "Linear machine".into(),
        LinAssembly::new(core.clone(), None, None, None).expect("valid assembly"),
        LinAssembly::new(rotor_core, None, None, None).expect("valid assembly"),
        Length::new::<millimeter>(2.0)
    ).is_err());
    ```
     */
    pub fn new(
        name: String,
        stator: LinAssembly,
        rotor: LinAssembly,
        geometric_air_gap: Length,
    ) -> Result<Self, Error> {
        // Both components may be skewed (skew angle != 0), but if one component is
        // staggered, the other must not be skewed.
        if stator.core().num_segments() > 1 && rotor.core().skew_angle() != 0.0 {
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

    /// Sets a new [`name`](MachineExt::name) for the machine.
    pub fn set_name(&mut self, name: String) {
        self.name = name;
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

    /// Returns the linear velocity for the given stator and rotor fundamental
    /// current frequencies.
    ///
    /// In [\[1\]](#linear_velocity_1), the following relationship between the
    /// stator and rotor current frequencies `fs` and `fr` for the fundamental
    /// [`pole_pairs`](MachineExt::pole_pairs) number `p` is given:
    ///
    /// `2π * fr = 2π * fs (1 - p (1 - s))` [\[1\]](#linear_velocity_1), eq.
    /// (2.63)
    ///
    /// This equation can be rewritten as:
    ///
    /// `2π * (fs - fr) / p = 2π * fs * (1 - s)`
    ///
    /// The term `2π * fs * (1 - s)` is the rotor mechanical angular rotating
    /// frequency `2π * fm`, see [\[1\]](#linear_velocity_1), p. 91. Therefore,
    /// the equation can be simplified to:
    ///
    /// `fm = (fs - fr) / p`
    ///
    /// The mechanical velocity `v` of the rotor relative to the stator
    /// is therefore:
    ///
    /// `v = w * fm`
    ///
    /// where `w` is the [`width`](LinCore::width) of the rotor
    /// [`core`](AssemblyExt::core).
    ///
    /// If there is no winding in stator or rotor, the corresponding frequency
    /// is set to zero.
    ///
    /// # Literature
    /// <a id="linear_velocity_1">\[1\]</a>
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
    /// let core = LinCore::new(LinCoreBuilder {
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
    /// let mut machine = LinMachine::new(
    ///     "Linear machine".into(),
    ///     LinAssembly::new(core.clone(), Some(Arc::new(winding.clone())), None, None).expect("valid assembly"),
    ///     LinAssembly::new(core, Some(Arc::new(winding)), None, None).expect("valid assembly"),
    ///     Length::new::<millimeter>(2.0)
    /// ).expect("valid machine");
    ///
    /// // Rotor frequency is 10 % of the stator frequency (slip of 0.1):
    /// let velo = machine.linear_velocity(Frequency::new::<hertz>(50.0), Frequency::new::<hertz>(5.0));
    ///
    /// assert_abs_diff_eq!(velo.get::<meter_per_second>(), 4.5, epsilon = 1e-3);
    /// ```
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
        return self.rotor().core().width() * mechanical_frequency;
    }

    /// Sets a new geometric air gap.
    ///
    /// If `geometric_air_gap` is positive, this sets a new air gap between the
    /// assemblies of the machine. If caching is active, all caches are cleared.
    /// If the new value isn't positive, an error is returned and `self` is not
    /// changed.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::{num::NonZeroU16, sync::Arc};
    ///
    /// use stem_machine::prelude::*;
    ///
    /// let core = LinCore::new(LinCoreBuilder {
    ///     axial_length: Length::new::<millimeter>(100.0),
    ///     axial_coil_overhang: Length::new::<millimeter>(0.0),
    ///     skew_angle: 0.0,
    ///     iron_fill_factor: 0.95,
    ///     material: Arc::new(Material::default()),
    ///     pole_pairs: NonZeroU16::new(1).expect("not zero"),
    ///     air_gap: Box::new(PlainAirGap::with_num_segments(0)),
    ///     flux_barrier: None,
    ///     height: Length::new::<millimeter>(20.0),
    ///     width: Length::new::<millimeter>(200.0),
    /// })
    /// .expect("valid core");
    ///
    /// let mut machine = LinMachine::new(
    ///     "Linear machine".into(),
    ///     LinAssembly::new(core.clone(), None, None, None).expect("valid assembly"),
    ///     LinAssembly::new(core, None, None, None).expect("valid assembly"),
    ///     Length::new::<millimeter>(2.0)
    /// ).expect("valid machine");
    ///
    /// assert_eq!(machine.core_air_gap().get::<millimeter>(), 2.0);
    ///
    /// // Positive value works
    /// assert!(machine.set_geometric_air_gap(Length::new::<millimeter>(3.0)).is_ok());
    ///
    /// assert_eq!(machine.core_air_gap().get::<millimeter>(), 3.0);
    ///
    /// // Nonpositive value doesn't work.
    /// assert!(machine.set_geometric_air_gap(Length::new::<millimeter>(-2.0)).is_err());
    /// assert!(machine.set_geometric_air_gap(Length::new::<millimeter>(0.0)).is_err());
    ///
    /// // Previous value stays unchanged.
    /// assert_eq!(machine.core_air_gap().get::<millimeter>(), 3.0);
    /// ```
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
        super::MachineRef::Lin(self)
    }
}

impl private::Sealed for LinMachine {}

/**
A builder struct for a [`LinMachine`].

This struct can be (fallibly) converted into a [`LinMachine`] via its
[`TryFrom`] / [`TryInto`] implementation. The conversion uses
[`LinMachine::new`] and can fail for the reasons outlined in the
documentation of that method. A [`LinMachine`] can also infallibly converted
back into a builder with [`From`] / [`Into`].

This struct is also used as an intermediate step during serialization /
deserialization of a [`LinMachine`]: The data is first deserialized into a
[`LinMachineBuilder`], which is then converted into a [`LinMachine`].
Likewise, serializing a [`LinMachine`] means converting it into a
[`LinMachineBuilder`] and then serializing the builder. The name of the
serialized struct is still "LinMachine"!

# Examples

```
use std::{num::NonZeroU16, sync::Arc};

use approxim::assert_abs_diff_eq;

use stem_machine::prelude::*;

let core = LinCore::new(LinCoreBuilder {
    axial_length: Length::new::<millimeter>(100.0),
    axial_coil_overhang: Length::new::<millimeter>(0.0),
    skew_angle: 0.0,
    iron_fill_factor: 0.95,
    material: Arc::new(Material::default()),
    pole_pairs: NonZeroU16::new(1).expect("not zero"),
    air_gap: Box::new(PlainAirGap::with_num_segments(0)),
    flux_barrier: None,
    height: Length::new::<millimeter>(20.0),
    width: Length::new::<millimeter>(200.0),
})
.expect("valid core");

let builder = LinMachineBuilder{
    name: "Linear machine".into(),
    stator: LinAssembly::new(core.clone(), None, None, None).expect("valid assembly"),
    rotor: LinAssembly::new(core, None, None, None).expect("valid assembly"),
    geometric_air_gap: Length::new::<millimeter>(2.0)
};
let machine = LinMachine::try_from(builder).expect("valid machine");

assert_eq!(machine.core_air_gap().get::<millimeter>(), 2.0);
assert_eq!(machine.geometric_air_gap().get::<millimeter>(), 2.0);
assert_eq!(machine.effective_air_gap().get::<millimeter>(), 2.0);

assert_abs_diff_eq!(machine.bounding_box().height(), 0.042, epsilon = 1e-6);
```
 */
#[derive(Serialize, Deserialize)]
pub struct LinMachineBuilder {
    /// The [`name`](MachineExt::name) of the machine.
    pub name: String,
    /// The [`stator`](MachineExt::stator) of the machine.
    pub stator: LinAssembly,
    /// The [`rotor`](MachineExt::stator) of the machine.
    pub rotor: LinAssembly,
    /// The [`geometric_air_gap`](MachineExt::geometric_air_gap) between stator
    /// and rotor.
    #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_quantity"))]
    #[cfg_attr(feature = "serde", serde(deserialize_with = "deserialize_quantity"))]
    pub geometric_air_gap: Length,
}

impl From<LinMachine> for LinMachineBuilder {
    fn from(value: LinMachine) -> Self {
        let geometric_air_gap = value.geometric_air_gap();
        LinMachineBuilder {
            name: value.name,
            stator: value.stator,
            rotor: value.rotor,
            geometric_air_gap,
        }
    }
}

impl TryFrom<LinMachineBuilder> for LinMachine {
    type Error = Error;

    fn try_from(value: LinMachineBuilder) -> Result<Self, Self::Error> {
        Self::new(
            value.name,
            value.stator,
            value.rotor,
            value.geometric_air_gap,
        )
    }
}
