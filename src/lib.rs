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
