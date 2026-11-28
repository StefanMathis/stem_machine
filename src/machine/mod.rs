#[cfg(feature = "caching")]
use mini_moka::sync::Cache;

use stem_winding::prelude::*;

pub mod lin_machine;
pub use lin_machine::*;

pub mod rot_machine;
pub use rot_machine::*;

pub mod machine_ext;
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
