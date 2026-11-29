pub mod assembly_ext;

use planar_geo::prelude::*;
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

pub enum AssemblyComponent {
    Core(Shape),
    Sleeve(Shape),
    SurfaceMagnet(PositionedMagnetShape),
    InteriorMagnet(PositionedMagnetShape),
    WindingZone(PositionedZoneContour),
}

impl Transformation for AssemblyComponent {
    fn translate(&mut self, shift: [f64; 2]) {
        match self {
            Self::Core(shape) => shape.translate(shift),
            Self::Sleeve(shape) => shape.translate(shift),
            Self::SurfaceMagnet(positioned_magnet_shape) => {
                positioned_magnet_shape.translate(shift)
            }
            Self::InteriorMagnet(positioned_magnet_shape) => {
                positioned_magnet_shape.translate(shift)
            }
            Self::WindingZone(positioned_zone_contour) => positioned_zone_contour.translate(shift),
        }
    }

    fn rotate(&mut self, center: [f64; 2], angle: f64) {
        match self {
            Self::Core(shape) => shape.rotate(center, angle),
            Self::Sleeve(shape) => shape.rotate(center, angle),
            Self::SurfaceMagnet(positioned_magnet_shape) => {
                positioned_magnet_shape.rotate(center, angle)
            }
            Self::InteriorMagnet(positioned_magnet_shape) => {
                positioned_magnet_shape.rotate(center, angle)
            }
            Self::WindingZone(positioned_zone_contour) => {
                positioned_zone_contour.rotate(center, angle)
            }
        }
    }

    fn scale(&mut self, factor: f64) {
        match self {
            Self::Core(shape) => shape.scale(factor),
            Self::Sleeve(shape) => shape.scale(factor),
            Self::SurfaceMagnet(positioned_magnet_shape) => positioned_magnet_shape.scale(factor),
            Self::InteriorMagnet(positioned_magnet_shape) => positioned_magnet_shape.scale(factor),
            Self::WindingZone(positioned_zone_contour) => positioned_zone_contour.scale(factor),
        }
    }

    fn line_reflection(&mut self, start: [f64; 2], stop: [f64; 2]) -> () {
        match self {
            Self::Core(shape) => shape.line_reflection(start, stop),
            Self::Sleeve(shape) => shape.line_reflection(start, stop),
            Self::SurfaceMagnet(positioned_magnet_shape) => {
                positioned_magnet_shape.line_reflection(start, stop)
            }
            Self::InteriorMagnet(positioned_magnet_shape) => {
                positioned_magnet_shape.line_reflection(start, stop)
            }
            Self::WindingZone(positioned_zone_contour) => {
                positioned_zone_contour.line_reflection(start, stop)
            }
        }
    }
}

pub struct AssemblyComponents {
    core: Option<Shape>,
    sleeve: Option<Shape>,
    surface_magnets: Magnets,
    interior_magnets: Magnets,
    winding_zones: WindingZones,
    linear_core_air_gap: Option<Length>,
}

impl Iterator for AssemblyComponents {
    type Item = AssemblyComponent;

    fn next(&mut self) -> Option<Self::Item> {
        let mut component = if let Some(shape) = self.core.take() {
            AssemblyComponent::Core(shape)
        } else if let Some(shape) = self.sleeve.take() {
            AssemblyComponent::Sleeve(shape)
        } else if let Some(shape) = self.surface_magnets.next() {
            AssemblyComponent::SurfaceMagnet(shape)
        } else if let Some(shape) = self.interior_magnets.next() {
            AssemblyComponent::InteriorMagnet(shape)
        } else if let Some(contour) = self.winding_zones.next() {
            AssemblyComponent::WindingZone(contour)
        } else {
            return None;
        };

        if let Some(core_air_gap) = self.linear_core_air_gap {
            component.line_reflection([0.0, 0.0], [1.0, 0.0]);
            component.translate([0.0, -core_air_gap.get::<meter>()]);
        }

        return Some(component);
    }
}

#[cfg(feature = "cairo")]
#[derive(Clone, Debug)]
pub enum AssemblyDrawable {
    Core(Drawable),
    Sleeve(Drawable),
    SurfaceMagnet {
        drawable: Drawable,
        is_north: bool,
        pole: usize,
        magnet_type: usize,
    },
    InteriorMagnet {
        drawable: Drawable,
        is_north: bool,
        pole: usize,
        magnet_type: usize,
    },
    WindingZone {
        drawable: Drawable,
        kind: DrawableKind,
    },
}

#[cfg(feature = "cairo")]
impl Transformation for AssemblyDrawable {
    fn translate(&mut self, shift: [f64; 2]) {
        match self {
            Self::Core(drawable) => drawable.translate(shift),
            Self::Sleeve(drawable) => drawable.translate(shift),
            Self::SurfaceMagnet {
                drawable,
                is_north: _,
                pole: _,
                magnet_type: _,
            } => drawable.translate(shift),
            Self::InteriorMagnet {
                drawable,
                is_north: _,
                pole: _,
                magnet_type: _,
            } => drawable.translate(shift),
            Self::WindingZone { drawable, kind: _ } => drawable.translate(shift),
        }
    }

    fn rotate(&mut self, center: [f64; 2], angle: f64) {
        match self {
            Self::Core(drawable) => drawable.rotate(center, angle),
            Self::Sleeve(drawable) => drawable.rotate(center, angle),
            Self::SurfaceMagnet {
                drawable,
                is_north: _,
                pole: _,
                magnet_type: _,
            } => drawable.rotate(center, angle),
            Self::InteriorMagnet {
                drawable,
                is_north: _,
                pole: _,
                magnet_type: _,
            } => drawable.rotate(center, angle),
            Self::WindingZone { drawable, kind: _ } => drawable.rotate(center, angle),
        }
    }

    fn scale(&mut self, factor: f64) {
        match self {
            Self::Core(drawable) => drawable.scale(factor),
            Self::Sleeve(drawable) => drawable.scale(factor),
            Self::SurfaceMagnet {
                drawable,
                is_north: _,
                pole: _,
                magnet_type: _,
            } => drawable.scale(factor),
            Self::InteriorMagnet {
                drawable,
                is_north: _,
                pole: _,
                magnet_type: _,
            } => drawable.scale(factor),
            Self::WindingZone { drawable, kind: _ } => drawable.scale(factor),
        }
    }

    fn line_reflection(&mut self, start: [f64; 2], stop: [f64; 2]) -> () {
        match self {
            Self::Core(drawable) => drawable.line_reflection(start, stop),
            Self::Sleeve(drawable) => drawable.line_reflection(start, stop),
            Self::SurfaceMagnet {
                drawable,
                is_north: _,
                pole: _,
                magnet_type: _,
            } => drawable.line_reflection(start, stop),
            Self::InteriorMagnet {
                drawable,
                is_north: _,
                pole: _,
                magnet_type: _,
            } => drawable.line_reflection(start, stop),
            Self::WindingZone { drawable, kind: _ } => drawable.line_reflection(start, stop),
        }
    }
}

#[cfg(feature = "cairo")]
impl AssemblyDrawable {
    pub fn draw(
        &self,
        context: &planar_geo::draw::cairo::Context,
    ) -> Result<(), planar_geo::draw::cairo::Error> {
        match self {
            AssemblyDrawable::Core(drawable) => drawable.draw(context),
            AssemblyDrawable::Sleeve(drawable) => drawable.draw(context),
            AssemblyDrawable::SurfaceMagnet { drawable, .. } => drawable.draw(context),
            AssemblyDrawable::InteriorMagnet { drawable, .. } => drawable.draw(context),
            AssemblyDrawable::WindingZone { drawable, .. } => drawable.draw(context),
        }
    }
}

#[cfg(feature = "cairo")]
pub struct AssemblyDrawables<'a> {
    core: Option<Drawable>,
    sleeve: Option<Drawable>,
    surface_magnets: Magnets,
    interior_magnets: Magnets,
    winding_zones: Option<stem_winding::draw::WindingZoneDrawables<'a>>,
    linear_core_air_gap: Option<Length>,
}

#[cfg(feature = "cairo")]
impl<'a> Iterator for AssemblyDrawables<'a> {
    type Item = AssemblyDrawable;

    fn next(&mut self) -> Option<Self::Item> {
        let mut drawable = if let Some(drawable) = self.core.take() {
            AssemblyDrawable::Core(drawable)
        } else if let Some(drawable) = self.sleeve.take() {
            AssemblyDrawable::Sleeve(drawable)
        } else if let Some(shape) = self.surface_magnets.next() {
            let is_north = shape.is_north;
            let magnet_type = shape.magnet_type;
            let pole = shape.pole;
            AssemblyDrawable::SurfaceMagnet {
                drawable: shape.into_drawable(),
                is_north,
                magnet_type,
                pole,
            }
        } else if let Some(shape) = self.interior_magnets.next() {
            let is_north = shape.is_north;
            let magnet_type = shape.magnet_type;
            let pole = shape.pole;
            AssemblyDrawable::SurfaceMagnet {
                drawable: shape.into_drawable(),
                is_north,
                magnet_type,
                pole,
            }
        } else if let Some((drawable, kind)) = self.winding_zones.as_mut().and_then(|w| w.next()) {
            AssemblyDrawable::WindingZone { drawable, kind }
        } else {
            return None;
        };

        if let Some(core_air_gap) = self.linear_core_air_gap {
            drawable.line_reflection([0.0, 0.0], [1.0, 0.0]);
            drawable.translate([0.0, -core_air_gap.get::<meter>()]);
        }

        return Some(drawable);
    }
}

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
        winding: Option<&dyn Winding>,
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
            is_symmetric: winding
                .map(|w| w.is_symmetric_in_core(core))
                .unwrap_or(true),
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
