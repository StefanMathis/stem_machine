/*!
Types and traits for linear and rotary electric machines.

# Overview

In the context of the stem framework, an electric machine converts between
electrical and mechanical energy. A machine that converts electrical energy
into mechanical energy is a motor; one that converts mechanical energy into
electrical energy is a generator.

An electric machine is composed of two assemblies of the same type that are
separated by an air gap. This crate defines two types: [`LinMachine`] (for
linear motion) composed of two [`LinAssembly`](crate::assembly::LinAssembly)s,
and [`RotMachine`] (for rotary motion) composed of two
[`RotAssembly`](crate::assembly::RotAssembly)s. The two assemblies are assigned
the roles of stator and rotor: the stator is fixed, whereas the rotor moves
relative to it.

 */
#![cfg_attr(feature = "doc-images",
cfg_attr(all(),
doc = ::embed_doc_image::embed_image!("lin_machine.svg", "docs/img/lin_machine.svg"),
doc = ::embed_doc_image::embed_image!("rot_machine.svg", "docs/img/rot_machine.svg"),
))]
#![cfg_attr(feature = "doc-images", doc = "![][lin_machine.svg]")]
#![cfg_attr(feature = "doc-images", doc = "")]
#![cfg_attr(
    feature = "doc-images",
    doc = "_Example of a linear machine with surface magnets and sleeves on rotor and stator_"
)]
#![cfg_attr(feature = "doc-images", doc = "")]
#![cfg_attr(feature = "doc-images", doc = "![][rot_machine.svg]")]
#![cfg_attr(feature = "doc-images", doc = "")]
#![cfg_attr(
    feature = "doc-images",
    doc = "_Example of a rotary machine with interior magnets_"
)]
#![cfg_attr(
    not(feature = "doc-images"),
    doc = "**Doc images not enabled**. Compile docs with `cargo doc --features 'doc-images'` and
Rust version >= 1.54."
)]
/*!

Besides [`LinMachine`] and [`RotMachine`], this module offers the [`Machine`],
[`MachineRef`] and [`MachineRefMut`] enums, which provide owning and borrowing
variants for working with either machine type. The [`MachineExt`] extension
trait defines a common interface implemented by all these machine types.

# Scope

The machine types describe the physical composition and geometry of an
electric machine. They provide access to the constituent assemblies and their
properties, but do not perform electromagnetic calculations such as determining
the force or torque.

Such calculations require a magnetic model, which is provided at a higher level
in the stem framework. For example, calculating the reluctance torque of a
reluctance motor requires determining its d- and q-axis inductances, which in
turn requires evaluating the magnetic flux distribution within the machine.
These quantities therefore cannot be determined from the machine geometry alone.

# Air gap

The air gap separating stator and rotor can be characterized in three different
ways:
- [`geometric_air_gap`](MachineExt::geometric_air_gap), the geometric distance
  between the assemblies. This value is primarily relevant for manufacturing
  considerations and ensuring sufficient clearance to avoid collisions between
  the assemblies. A winding mounted on a [`PlainAirGap`] occupies its full
  configured height between the core and the free air gap. A sleeve, if
  present, covers the winding. Empty winding zones occupy no space.
- [`core_air_gap`](MachineExt::core_air_gap), the geometric distance
  between the cores of the assemblies. Since the relative permeability of the
  cores is usually several orders of magnitude higher than that of the other
  components (e.g. [sleeves](crate::assembly::AssemblyExt::sleeve) and
  [surface magnets](crate::assembly::AssemblyExt::surface_magnet_assembly)),
  this distance largely determines the magnetic reluctance of the air-gap region.
- [`effective_air_gap`](MachineExt::effective_air_gap), the magnetically
  effective air gap between the cores. If the core surfaces are not smooth, e.g.
  due to slotting, the magnetic permeance of the air gap is reduced. This effect
  is accounted for by the
  [`carter_factor`](crate::assembly::AssemblyExt::carter_factor), which
  increases the [`core_air_gap`](MachineExt::core_air_gap) to obtain the
  effective air gap. For the actual calculation, see
  [`AssemblyExt::effective_air_gap`](crate::assembly::AssemblyExt::effective_air_gap).
 */
#![cfg_attr(feature = "doc-images",
cfg_attr(all(),
doc = ::embed_doc_image::embed_image!("air_gap.svg", "docs/img/air_gap.svg"), ))]
#![cfg_attr(feature = "doc-images", doc = "")]
#![cfg_attr(feature = "doc-images", doc = "![Air gap comparison][air_gap.svg]")]
#![cfg_attr(
    not(feature = "doc-images"),
    doc = "**Doc images not enabled**. Compile docs with `cargo doc --features 'doc-images'` and
Rust version >= 1.54."
)]
/*!

When assembling a [`RotMachine`], these parameters are determined by the
[`air_gap_radii`](crate::assembly::RotAssembly::air_gap_radius) of stator and
rotor. For a [`LinMachine`] however, one of these values can be arbitrarily
chosen and the other two are derived from it, see [`LinMachine::new`]. In both
cases, the stator and rotor values for
[`AssemblyExt::core_air_gap`](crate::assembly::AssemblyExt::core_air_gap) and
[`AssemblyExt::effective_air_gap`](crate::assembly::AssemblyExt::effective_air_gap)
are set to the same resulting value when building the machine.

# Caching

If the `caching` feature is enabled, a dynamic, thread-safe bounded LRU
cache is used for expensive calculations that depend on runtime inputs,
such as [`MachineExt::skew_factor`]. Caching can be enabled or disabled at
runtime via [`LinMachine::enable_caching`],
[`RotMachine::enable_caching`], [`Machine::enable_caching`] and
[`MachineRefMut::enable_caching`]. These functions also enable / disable caching
for the stator and rotor assemblies, see the
[assembly module documentation](crate::assembly). Disabling caching discards
the current cache. A new cache is created when caching is enabled again.

# Serialization and deserialization

The owning machine types [`Machine`], [`LinMachine`] and [`RotMachine`]
implement [`serde::Serialize`] and [`serde::Deserialize`] if the `serde` feature
is enabled. They also implement [`DatabaseEntry`](serde_mosaic::DatabaseEntry)
and can therefore be stored in or retrieved from a database. See the
[serde_mosaic] crate documentation for details.
*/

#[cfg(feature = "caching")]
use mini_moka::sync::Cache;

use stem_winding::prelude::*;

mod lin_machine;
pub use lin_machine::*;

mod rot_machine;
pub use rot_machine::*;

mod machine_ext;
pub use machine_ext::*;

#[derive(Clone)]
struct MachineConstCache {
    geometric_air_gap: Length,
}

impl MachineConstCache {
    fn new(geometric_air_gap: Length) -> Self {
        MachineConstCache { geometric_air_gap }
    }
}

#[cfg(feature = "caching")]
#[derive(Clone)]
struct MachineMapCache {
    skew_factor: Cache<SpatialOrder, f64>,
}

#[cfg(feature = "caching")]
impl MachineMapCache {
    fn new() -> Self {
        // 50 is an empirical value to not create gigantic caches while at the
        // same time allow for the caching of a sufficient number of spatial
        // orders for each phase.
        let cached_spatial_orders = 50;

        Self {
            skew_factor: Cache::new(cached_spatial_orders),
        }
    }
}
