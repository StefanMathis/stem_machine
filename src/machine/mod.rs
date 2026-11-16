#[cfg(feature = "caching")]
use std::num::NonZeroU16;

#[cfg(feature = "caching")]
use mini_moka::sync::Cache;

use stem_winding::prelude::*;

pub mod rot_machine;
pub use rot_machine::*;

pub mod machine_ext;
pub use machine_ext::*;

#[cfg(feature = "caching")]
#[derive(Hash, Copy, Clone, PartialEq, Eq)]
struct PhaseSpatialOrderKey {
    phase: NonZeroU16,
    spatial_order: SpatialOrder,
}

#[derive(Clone)]
struct MachineConstCache {
    geometrical_air_gap: Length,
}

#[cfg(feature = "caching")]
#[derive(Clone)]
struct MachineMapCache {
    rotor_to_stator_current_conversion_factor: Cache<PhaseSpatialOrderKey, f64>,
    rotor_to_stator_voltage_conversion_factor: Cache<PhaseSpatialOrderKey, f64>,
    convert_stator_main_to_coupling_inductance: Cache<PhaseSpatialOrderKey, f64>,
    skew_factor: Cache<PhaseSpatialOrderKey, f64>,
}

#[cfg(feature = "caching")]
impl MachineMapCache {
    fn new(phases: u64) -> Self {
        // 50 is an empirical value to not create gigantic caches while at the
        // same time allow for the caching of a sufficient number of spatial
        // orders for each phase.
        let cached_spatial_orders = 50;

        let cached_phase_spatial_orders = phases * cached_spatial_orders;

        Self {
            rotor_to_stator_current_conversion_factor: Cache::new(cached_phase_spatial_orders),
            rotor_to_stator_voltage_conversion_factor: Cache::new(cached_phase_spatial_orders),
            convert_stator_main_to_coupling_inductance: Cache::new(cached_phase_spatial_orders),
            skew_factor: Cache::new(cached_spatial_orders),
        }
    }
}
