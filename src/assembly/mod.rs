pub mod assembly_ext;

#[cfg(feature = "caching")]
use std::num::NonZeroU16;

pub use assembly_ext::*;

pub mod lin_assembly;
pub use lin_assembly::*;

pub mod rot_assembly;
pub use rot_assembly::*;

pub mod sleeve;
pub use sleeve::*;

use stem_winding::prelude::*;

#[cfg(feature = "caching")]
use mini_moka::sync::Cache;

fn infinite_length() -> Length {
    return Length::new::<meter>(std::f64::INFINITY);
}

#[derive(Clone)]
struct AssemblyConstCache {
    effective_air_gap: Length,
    core_air_gap: Length,
    pole_coverage: f64,
    core_mass: VarQuantity<Mass>,
    wire_mass: VarQuantity<Mass>,
    surface_magnets_mass: VarQuantity<Mass>,
    interior_magnets_mass: VarQuantity<Mass>,
    is_symmetric: bool,
    pole_pairs: NonZeroU16,
    slots: u16,
    phases: u16,
    num_surface_magnets: usize,
}

impl AssemblyConstCache {
    fn new(
        core: CoreRef<'_>,
        winding: Option<&Box<dyn Winding>>,
        surface_magnet_assembly: Option<&MagnetAssembly>,
    ) -> AssemblyConstCache {
        AssemblyConstCache {
            effective_air_gap: infinite_length(),
            core_air_gap: infinite_length(),
            pole_coverage: core.pole_coverage(surface_magnet_assembly),
            core_mass: core.mass(),
            wire_mass: winding
                .map(|w| {
                    w.coil_properties_iter(core.as_core_ref())
                        .map(|cp| VarQuantity::from(cp.volume()) * cp.material().mass_density())
                        .sum()
                })
                .unwrap_or_default(),
            surface_magnets_mass: surface_magnet_assembly
                .as_ref()
                .map(|ma| core.surface_magnets_mass(ma))
                .unwrap_or_default(),
            interior_magnets_mass: core.interior_magnets_mass(),
            is_symmetric: winding.map(|w| w.is_symmetric(core)).unwrap_or(true),
            pole_pairs: core.pole_pairs(),
            slots: core.slots(),
            phases: winding.map(|w| w.phases().get()).unwrap_or_default(),
            num_surface_magnets: surface_magnet_assembly
                .as_ref()
                .map(|ma| core.num_surface_magnets(ma).get())
                .unwrap_or_default(),
        }
    }
}

#[cfg(feature = "caching")]
#[derive(Hash, Copy, Clone, PartialEq, Eq)]
struct PhaseSpatialOrderKey {
    phase: NonZeroU16,
    spatial_order: SpatialOrder,
}

#[cfg(feature = "caching")]
#[derive(Clone)]
struct AssemblyMapCache {
    resistance: Cache<u16, VarQuantity<ElectricalResistance>>,
    main_inductance: Cache<PhaseSpatialOrderKey, VarQuantity<Inductance>>,
    air_gap_leakage_inductance: Cache<PhaseSpatialOrderKey, VarQuantity<Inductance>>,
    end_winding_leakage_inductance: Cache<PhaseSpatialOrderKey, VarQuantity<Inductance>>,
    slot_leakage_inductance: Cache<PhaseSpatialOrderKey, VarQuantity<Inductance>>,
    winding_factor: Cache<PhaseSpatialOrderKey, f64>,
    slot_opening_factor: Cache<SpatialOrder, f64>,
    current_to_electric_loading_conversion_factor: Cache<u16, ReciprocalLength>,
    flux_linkage_per_air_gap_flux_density: Cache<PhaseSpatialOrderKey, Area>,
}

#[cfg(feature = "caching")]
impl AssemblyMapCache {
    fn new(phases: u64) -> Self {
        // 50 is an empirical value to not create gigantic caches while at the
        // same time allow for the caching of a sufficient number of spatial
        // orders for each phase.
        let cached_spatial_orders = 50;

        let cached_phase_spatial_orders = phases * cached_spatial_orders;

        Self {
            resistance: Cache::new(phases),
            main_inductance: Cache::new(cached_phase_spatial_orders),
            air_gap_leakage_inductance: Cache::new(cached_phase_spatial_orders),
            end_winding_leakage_inductance: Cache::new(cached_phase_spatial_orders),
            slot_leakage_inductance: Cache::new(cached_phase_spatial_orders),
            winding_factor: Cache::new(cached_phase_spatial_orders),
            slot_opening_factor: Cache::new(cached_spatial_orders),
            current_to_electric_loading_conversion_factor: Cache::new(phases),
            flux_linkage_per_air_gap_flux_density: Cache::new(phases),
        }
    }
}
