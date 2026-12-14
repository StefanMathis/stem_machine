/*!
[`RotMachine`]: crate::machine::RotMachine
[`LinMachine`]: crate::machine::LinMachine
[`RotAssembly`]: crate::assembly::RotAssembly
[`LinAssembly`]: crate::assembly::LinAssembly
[`Sleeve`]: crate::assembly::Sleeve
[`MachineExt`]: crate::machine::MachineExt
[`AssemblyExt`]: crate::assembly::AssemblyExt
[`stator`]: crate::machine::MachineExt::stator
[`rotor`]: crate::machine::MachineExt::rotor
[`geometric_air_gap`]: crate::machine::MachineExt::geometric_air_gap
[`core_air_gap`]: crate::machine::MachineExt::core_air_gap
[`effective_air_gap`]: crate::machine::MachineExt::effective_air_gap
[`AssemblyConfig`]: crate::assembly::AssemblyConfig
[`Machine`]: crate::machine::Machine
[`MachineRef`]: crate::machine::MachineRef
[`MachineRefMut`]: crate::machine::MachineRefMut
[`Assembly`]: crate::assembly::Assembly
[`AssemblyRef`]: crate::assembly::AssemblyRef
[`AssemblyRefMut`]: crate::assembly::AssemblyRefMut
[`slot_leakage_inductance`]: crate::assembly::AssemblyExt::slot_leakage_inductance
*/
#![cfg_attr(feature = "doc-images",
cfg_attr(all(),
doc = ::embed_doc_image::embed_image!(
    "rot_machine.svg", "docs/img/rot_machine.svg"
),
doc = ::embed_doc_image::embed_image!(
    "lin_machine.svg", "docs/img/lin_machine.svg"
),
doc = ::embed_doc_image::embed_image!("air_gap.svg", "docs/img/air_gap.svg"),
))]
#![cfg_attr(
    not(feature = "doc-images"),
    doc = "**Doc images not enabled**. Compile docs with
    `cargo doc --features 'doc-images'` and Rust version >= 1.54."
)]
#![doc = include_str!("../docs/main.md")]
#![deny(missing_docs)]

pub mod assembly;
pub mod error;
pub mod machine;

#[doc(hidden)]
pub use stem_winding;

#[doc(hidden)]
pub use stem_winding::stem_core;

#[doc(hidden)]
pub use stem_winding::stem_magnet;

#[doc(hidden)]
pub use stem_winding::stem_material;

#[doc(hidden)]
pub use stem_winding::stem_slot;

#[doc(hidden)]
pub use stem_winding::stem_wire;

pub mod prelude {
    //! This module serves as the general interface to the entire machine
    //! description layer of the stem framework.
    //!
    //! The module exports the machine and assembly types and traits defined in
    //! this crate. Additionally, it also reexports the types from all
    //! supporting crates which define the individual components of a machine:
    //! [stem_core], [stem_magnet], [stem_material], [stem_slot],
    //! [stem_winding], and [stem_wire].

    pub use crate::assembly::*;
    pub use crate::machine::*;

    #[doc(hidden)]
    pub use stem_winding::prelude::*;

    #[doc(hidden)]
    pub use planar_geo::prelude::*;
}

mod private {
    /// Sealed trait for [`AssemblyExt`](crate::assembly::AssemblyExt) and
    /// [`MachineExt`](crate::assembly::MachineExt).
    pub trait Sealed {}
}

#[cfg(feature = "caching")]
fn cached<K, V, C>(
    key: K,
    cache: Option<&C>,
    get: impl FnOnce(&C, &K) -> Option<V>,
    insert: impl FnOnce(&C, K, V),
    calculate: impl FnOnce() -> V,
) -> V
where
    V: Clone,
{
    if let Some(cache) = cache {
        if let Some(cached) = get(cache, &key) {
            return cached;
        }

        let result = calculate();
        insert(cache, key, result.clone());
        result
    } else {
        calculate()
    }
}
