/*!
Types and traits for stator and rotor assemblies, each consisting of a
magnetic [`Core`] and optional components such as [`Winding`]s,
[`MagnetAssembly`]s or [`Sleeve`]s.

# Overview

[stem_machine](crate) defines two types of electrical machines: rotary
machines ([`RotMachine`](crate::machine::RotMachine)) and linear machines
([`LinMachine`](crate::machine::LinMachine)). Correspondingly, this module
provides [`RotAssembly`] and [`LinAssembly`] types, representing the stator
or rotor of the respective machine type.

In addition to these two base types, there are several enum types, such as
[`Assembly`], [`AssemblyRef`] and [`AssemblyRefMut`], which provide owning
and borrowing variants for working with either assembly type. The
[`AssemblyExt`] extension trait defines a common interface implemented by all
these assembly types.

Every assembly is built around either a [`RotCore`] or a [`LinCore`],
depending on the machine type. Additional components can be mounted on or
inside the core, including a [`Winding`], surface-mounted or interior
[`MagnetAssembly`]s, and a [`Sleeve`] covering the air-gap surface of the
core.

The following images show examples of rotary and linear assemblies:

 */
#![cfg_attr(feature = "doc-images",
cfg_attr(all(),
doc = ::embed_doc_image::embed_image!("lin_rotor.svg", "docs/img/lin_rotor.svg"),
doc = ::embed_doc_image::embed_image!("rot_rotor.svg", "docs/img/rot_rotor.svg"),
))]
#![cfg_attr(feature = "doc-images", doc = "")]
#![cfg_attr(
    feature = "doc-images",
    doc = "![Linear rotor with surface magnets][lin_rotor.svg]"
)]
#![cfg_attr(feature = "doc-images", doc = "")]
#![cfg_attr(
    feature = "doc-images",
    doc = "_A linear assembly with surface magnets_"
)]
#![cfg_attr(feature = "doc-images", doc = "")]
#![cfg_attr(
    feature = "doc-images",
    doc = "![Rotary rotor with interior magnets and a winding][rot_rotor.svg]"
)]
#![cfg_attr(feature = "doc-images", doc = "")]
#![cfg_attr(
    feature = "doc-images",
    doc = "_A rotary assembly with interior magnets and a cage winding_"
)]
#![cfg_attr(feature = "doc-images", doc = "")]
#![cfg_attr(
    not(feature = "doc-images"),
    doc = "**Doc images not enabled**. Compile docs with `cargo doc --features 'doc-images'` and Rust version >= 1.54."
)]
/*!

# Caching

Some constant properties that are expensive to calculate, such as
[`AssemblyExt::pole_coverage`], are precomputed during construction and
stored in a static cache associated with the assembly. When a property is
available both through [`AssemblyExt`] and one of its components (see, for
example, [`AssemblyExt::pole_coverage`] and [`CoreExt::pole_coverage`]),
it is recommended to use the assembly-level method. It simply returns the
precomputed value and is therefore very cheap.

If the `caching` feature is enabled, a dynamic, thread-safe bounded LRU
cache is used for expensive calculations that depend on runtime inputs,
such as [`AssemblyExt::main_inductance`], which requires specifying the
phase and spatial order. The cache is mainly used for winding properties, but
there are a few non-winding methods like [`AssemblyExt::slot_opening_factor`]
which also benefit from the cache.

Caching can be enabled or disabled at construction time via
[`AssemblyConfig::enable_caching`] or at runtime for owning or mutable
assembly types via [`LinAssembly::enable_caching`],
[`RotAssembly::enable_caching`], [`Assembly::enable_caching`] and
[`AssemblyRefMut::enable_caching`]. Disabling caching
discards the current cache. A new cache is created when caching is enabled
again.
*/

use planar_geo::prelude::*;
use std::num::NonZeroU16;

mod assembly_ext;
pub use assembly_ext::*;

mod lin_assembly;
pub use lin_assembly::*;

mod rot_assembly;
pub use rot_assembly::*;

mod sleeve;
pub use sleeve::*;

use stem_winding::prelude::*;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg(feature = "caching")]
use mini_moka::sync::Cache;

// Helper functions providing default values for deserialization
fn default_epsilon() -> f64 {
    planar_geo::DEFAULT_EPSILON
}
fn default_max_relative() -> f64 {
    planar_geo::DEFAULT_MAX_RELATIVE
}
fn default_is_stator() -> bool {
    true
}
fn infinite_length() -> Length {
    Length::new::<meter>(f64::INFINITY)
}

/**
A configuration helper struct for assemblies (structs implementing
[`AssemblyExt`]).

This struct provides metadata for assemblies that is not specified by
its components alone, such as its role (stator or rotor), air gap lengths and
tolerances for collision checks during construction of assemblies.

The [`Default`] values of each field are part of the field description.
 */
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
pub struct AssemblyConfig {
    /// The air gap between the magnetic cores returned by
    /// [`AssemblyExt::core_air_gap`], see its documentation for details.
    ///
    /// Defaults to inf m.
    #[cfg_attr(feature = "serde", serde(default = "infinite_length"))]
    #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_quantity"))]
    #[cfg_attr(feature = "serde", serde(deserialize_with = "deserialize_quantity"))]
    pub core_air_gap: Length,
    /// The effective air gap returned by [`AssemblyExt::effective_air_gap`],
    /// see its documentation for details.
    ///
    /// Defaults to inf m.
    #[cfg_attr(feature = "serde", serde(default = "infinite_length"))]
    #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_quantity"))]
    #[cfg_attr(feature = "serde", serde(deserialize_with = "deserialize_quantity"))]
    pub effective_air_gap: Length,
    /// The absolute tolerance used for collision checks when assembling a
    /// [`LinAssembly`] or [`RotAssembly`]. This value is passed as `epsilon`
    /// into [`CoreExt::assembly_check`].
    ///
    /// Defaults to [`planar_geo::DEFAULT_EPSILON`].
    #[cfg_attr(feature = "serde", serde(default = "default_epsilon"))]
    pub epsilon: f64,
    /// The relative tolerance used for collision checks when assembling a
    /// [`LinAssembly`] or [`RotAssembly`]. This value is passed as `epsilon`
    /// into [`CoreExt::assembly_check`].
    ///
    /// Defaults to [`planar_geo::DEFAULT_MAX_RELATIVE`].
    #[cfg_attr(feature = "serde", serde(default = "default_max_relative"))]
    pub max_relative: f64,
    /// The role of the assembly: stator or rotor. This property is overwritten
    /// when assemblies are combined into a machine, see
    /// [`AssemblyExt::is_stator`].
    ///
    /// Defaults to true.
    #[cfg_attr(feature = "serde", serde(default = "default_is_stator"))]
    pub is_stator: bool,
    /// Whether caching should be enabled for the assembly.
    ///
    /// This setting has no effect unless the `caching` feature is enabled. If
    /// that is the case, setting this to true enables caching, false disables
    /// it. If this field is `None`, the cache is enabled if the assembly has a
    /// winding and disabled otherwise. See the
    /// [module-level documentation](crate::assembly) for more information.
    ///
    /// Defaults to None.
    #[cfg_attr(feature = "serde", serde(default))]
    pub enable_caching: Option<bool>,
}

impl Default for AssemblyConfig {
    fn default() -> Self {
        Self {
            effective_air_gap: infinite_length(),
            core_air_gap: infinite_length(),
            epsilon: default_epsilon(),
            max_relative: default_max_relative(),
            is_stator: default_is_stator(),
            enable_caching: None,
        }
    }
}

/// A [`Shape`] or [`Contour`] representing an assembly component (core, magnet,
/// winding zone or sleeve).
///
/// This enum is yielded by the [`AssemblyComponents`] iterator, which is
/// produced by [`AssemblyExt::components`]. Its variants wrap either a
/// [`Shape`] or a [`Contour`] belonging to a component of an assembly,
/// sometimes together with some metadata (for example, the [`Zone`] index of a
/// [`Contour`] representing a winding zone). It can be converted into a
/// [`Geometry`] via [`From`] / [`Into`].
#[derive(Debug, Clone)]
pub enum AssemblyComponent {
    /// The shape of the [`core`](AssemblyExt::core). This variant is yielded
    /// exactly once by [`AssemblyComponents`].
    Core(Shape),
    /// The shape of the [`sleeve`](AssemblyExt::sleeve). If a sleeve is
    /// present, this variant is yielded once; otherwise, it is not yielded.
    /// [`AssemblyComponents`].
    Sleeve(Shape),
    /// The shape of a magnet belonging to the
    /// [`surface_magnet_assembly`](AssemblyExt::surface_magnet_assembly).
    ///
    /// This variant is yielded once for each surface magnet in the
    /// cross-sectional view. For example, if an assembly has four poles and a
    /// surface magnet assembly with two tangential magnets per pole
    /// ([`MagnetAssembly::num_tangential`] is two), this variant is yielded
    /// eight times.
    ///
    /// Internally, [`AssemblyComponents`] uses the [`Magnets`] iterator to
    /// produce the [`PositionedMagnetShape`]s. See the documentation of
    /// [`Magnets`] and [`PositionedMagnetShape`] for details.
    SurfaceMagnet(PositionedMagnetShape),
    /// The shape of a magnet belonging to one of the
    /// [`interior_magnet_assemblies`](AssemblyExt::interior_magnet_assemblies).
    ///
    /// This variant is yielded once for each interior magnet in the
    /// cross-sectional view. For example, if an assembly has four poles and two
    /// interior magnet assemblies with one tangential magnet per pole
    /// ([`MagnetAssembly::num_tangential`] is one for both assemblies), this
    /// variant is yielded eight times.
    ///
    /// Internally, [`AssemblyComponents`] uses the [`Magnets`] iterator to
    /// produce the [`PositionedMagnetShape`]s. See the documentation of
    /// [`Magnets`] and [`PositionedMagnetShape`] for details.
    InteriorMagnet(PositionedMagnetShape),
    /// The contour of the [`Zone`] of a [`Winding`]. This variant is yielded
    /// once for each layer-slot combination.
    ///
    /// Internally, [`AssemblyComponents`] uses the
    /// [`AssemblyExt::winding_zones`] iterator to produce the
    /// [`PositionedZoneContour`]s. See its documentation for details.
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

    fn line_reflection(&mut self, start: [f64; 2], stop: [f64; 2]) {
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

impl From<AssemblyComponent> for Geometry {
    fn from(value: AssemblyComponent) -> Self {
        match value {
            AssemblyComponent::Core(shape) => Geometry::Shape(shape),
            AssemblyComponent::Sleeve(shape) => Geometry::Shape(shape),
            AssemblyComponent::SurfaceMagnet(positioned_magnet_shape) => {
                Geometry::Shape(positioned_magnet_shape.shape)
            }
            AssemblyComponent::InteriorMagnet(positioned_magnet_shape) => {
                Geometry::Shape(positioned_magnet_shape.shape)
            }
            AssemblyComponent::WindingZone(positioned_zone_contour) => {
                Geometry::Contour(positioned_zone_contour.contour)
            }
        }
    }
}

/// An iterator over all [`AssemblyComponent`]s of an assembly.
///
/// This iterator is created by [`AssemblyExt::components`]. See the method
/// documentation for details and examples.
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
        } else {
            let contour = self.winding_zones.next()?;
            AssemblyComponent::WindingZone(contour)
        };

        if let Some(core_air_gap) = self.linear_core_air_gap {
            component.line_reflection([0.0, 0.0], [1.0, 0.0]);
            component.translate([0.0, -core_air_gap.get::<meter>()]);
        }

        Some(component)
    }
}

/// [`Drawable`] of an assembly component (core, magnet, winding zone or
/// sleeve).
///
/// This enum is yielded by the [`AssemblyDrawables`] iterator, which is
/// produced by [`AssemblyExt::drawables`]. All of its variants wrap a
/// [`Drawable`]. Some variants also include metadata, such as the pole index
/// for a magnet. Each variant can be converted into a [`Drawable`] via
/// [`From`] / [`Into`].
#[cfg(feature = "cairo")]
#[derive(Clone, Debug)]
pub enum AssemblyDrawable {
    /// The drawable shape of the [`core`](AssemblyExt::core). This variant is
    /// yielded exactly once by [`AssemblyDrawables`].
    Core(Drawable),
    /// The drawable shape of the [`sleeve`](AssemblyExt::sleeve). If a sleeve
    /// is present, this variant is yielded once; otherwise, it is not yielded.
    /// [`AssemblyDrawables`].
    Sleeve(Drawable),
    /// The drawable shape of a magnet belonging to the
    /// [`surface_magnet_assembly`](AssemblyExt::surface_magnet_assembly).
    ///
    /// This variant is yielded once for each surface magnet in the
    /// cross-sectional view. For example, if an assembly has four poles and a
    /// surface magnet assembly with two tangential magnets per pole
    /// ([`MagnetAssembly::num_tangential`] is two), this variant is yielded
    /// eight times.
    ///
    /// Internally, [`AssemblyComponents`] uses the [`Magnets`] iterator to
    /// produce a [`PositionedMagnetShape`], whose fields are then moved into
    /// this variant. See the documentation of [`Magnets`] and
    /// [`PositionedMagnetShape`] for details.
    SurfaceMagnet {
        /// Drawable magnet shape.
        drawable: Drawable,
        /// Whether the shape represents a north or a south pole magnet.
        is_north: bool,
        /// The magnetic pole this magnet shape belongs to.
        pole: usize,
        /// Type of the magnet, see [`PositionedMagnetShape::magnet_type`].
        magnet_type: usize,
    },
    /// The drawable shape of a magnet belonging to one of the
    /// [`interior_magnet_assemblies`](AssemblyExt::interior_magnet_assemblies).
    ///
    /// This variant is yielded once for each interior magnet in the
    /// cross-sectional view. For example, if an assembly has four poles and two
    /// interior magnet assemblies with one tangential magnet per pole
    /// ([`MagnetAssembly::num_tangential`] is one for both assemblies), this
    /// variant is yielded eight times.
    ///
    /// Internally, [`AssemblyComponents`] uses the [`Magnets`] iterator to
    /// produce a [`PositionedMagnetShape`], whose fields are then moved into
    /// this variant. See the documentation of [`Magnets`] and
    /// [`PositionedMagnetShape`] for details.
    InteriorMagnet {
        /// Drawable magnet shape.
        drawable: Drawable,
        /// Whether the shape represents a north or a south pole magnet.
        is_north: bool,
        /// The magnetic pole this magnet shape belongs to.
        pole: usize,
        /// Type of the magnet, see [`PositionedMagnetShape::magnet_type`].
        magnet_type: usize,
    },
    /// The drawable contour of the [`Zone`] of a [`Winding`]. This variant is
    /// yielded once for each layer-slot combination.
    ///
    /// Internally, [`AssemblyComponents`] uses the
    /// [`AssemblyExt::winding_zones`] iterator to produce the
    /// [`PositionedZoneContour`]s. See its documentation for details.
    WindingZone {
        /// Drawable zone contour.
        drawable: Drawable,
        /// Description of the drawable. See [`DrawableKind`] for details.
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

    fn line_reflection(&mut self, start: [f64; 2], stop: [f64; 2]) {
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
    /// Draws the wrapped [`Drawable`] onto the `context`.
    ///
    /// See [`Drawable::draw`] for details.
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
impl From<AssemblyDrawable> for Drawable {
    fn from(value: AssemblyDrawable) -> Self {
        match value {
            AssemblyDrawable::Core(drawable) => drawable,
            AssemblyDrawable::Sleeve(drawable) => drawable,
            AssemblyDrawable::SurfaceMagnet { drawable, .. } => drawable,
            AssemblyDrawable::InteriorMagnet { drawable, .. } => drawable,
            AssemblyDrawable::WindingZone { drawable, .. } => drawable,
        }
    }
}

#[cfg(feature = "cairo")]
impl From<AssemblyDrawable> for Geometry {
    fn from(value: AssemblyDrawable) -> Self {
        match value {
            AssemblyDrawable::Core(drawable) => drawable.geometry,
            AssemblyDrawable::Sleeve(drawable) => drawable.geometry,
            AssemblyDrawable::SurfaceMagnet { drawable, .. } => drawable.geometry,
            AssemblyDrawable::InteriorMagnet { drawable, .. } => drawable.geometry,
            AssemblyDrawable::WindingZone { drawable, .. } => drawable.geometry,
        }
    }
}

/// An iterator over all [`AssemblyDrawable`]s of an assembly.
///
/// This iterator is created by [`AssemblyExt::drawables`]. See the method
/// documentation for details and examples.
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

        Some(drawable)
    }
}

#[derive(Clone)]
struct AssemblyConstCache {
    // Distance from the nominal core surface to the free air gap, including the sleeve.
    surface_offset: Length,
    pole_coverage: f64,
    core_mass: VarQuantity<Mass>,
    winding_mass: VarQuantity<Mass>,
    surface_magnets_mass: VarQuantity<Mass>,
    interior_magnets_mass: VarQuantity<Mass>,
    sleeve_mass: VarQuantity<Mass>,
    is_symmetric: bool,
    pole_pairs: NonZeroU16,
    slots: u16,
    phases: u16,
    num_surface_magnets: usize,
}

impl AssemblyConstCache {
    fn new(
        core: CoreRef<'_>,
        sleeve: Option<&SleeveParams>,
        winding: Option<&dyn Winding>,
        surface_magnet_assembly: Option<&MagnetAssembly>,
    ) -> AssemblyConstCache {
        // Both surface magnets and air-gap winding zones start at the core.
        // Empty winding space does not displace the sleeve or reduce clearance.
        let winding_height = winding
            .and_then(|_| (core.air_gap() as &dyn std::any::Any).downcast_ref::<PlainAirGap>())
            .map(|gap| gap.air_gap_winding_height)
            .unwrap_or_default();
        let magnet_height = surface_magnet_assembly
            .map(|ma| Length::new::<meter>(ma.magnet().shape().bounding_box().ymax()))
            .unwrap_or_default();
        let surface_offset = winding_height.max(magnet_height)
            + sleeve.map(SleeveParams::thickness).unwrap_or_default();
        AssemblyConstCache {
            surface_offset,
            pole_coverage: core.pole_coverage(surface_magnet_assembly),
            core_mass: core.mass(),
            sleeve_mass: sleeve
                .map(|s| Sleeve::new(s, core, surface_offset).mass())
                .unwrap_or_default(),
            winding_mass: winding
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
    air_gap_leakage_inductance: Cache<u16, VarQuantity<Inductance>>,
    end_winding_leakage_inductance: Cache<u16, VarQuantity<Inductance>>,
    slot_leakage_inductance: Cache<u16, VarQuantity<Inductance>>,
    winding_factor: Cache<PhaseSpatialOrderKey, f64>,
    slot_opening_factor: Cache<SpatialOrder, f64>,
    current_to_electric_loading_conversion_factor: Cache<u16, ReciprocalLength>,
    flux_linkage_per_air_gap_flux_density: Cache<PhaseSpatialOrderKey, Area>,
    end_winding_half_turn_length: Cache<Zone, Length>,
}

#[cfg(feature = "caching")]
impl AssemblyMapCache {
    fn new(phases: u64, slots: u64, layers: u64) -> Self {
        // 20 is an empirical value to not create gigantic caches while at the
        // same time allow for the caching of a sufficient number of spatial
        // orders for each phase.
        let cached_spatial_orders = 20;

        let cached_phase_spatial_orders = phases * cached_spatial_orders;

        Self {
            resistance: Cache::new(phases),
            main_inductance: Cache::new(cached_phase_spatial_orders),
            air_gap_leakage_inductance: Cache::new(phases),
            end_winding_leakage_inductance: Cache::new(phases),
            slot_leakage_inductance: Cache::new(phases),
            winding_factor: Cache::new(cached_phase_spatial_orders),
            slot_opening_factor: Cache::new(cached_spatial_orders),
            current_to_electric_loading_conversion_factor: Cache::new(phases),
            flux_linkage_per_air_gap_flux_density: Cache::new(phases),
            end_winding_half_turn_length: Cache::new(slots * layers),
        }
    }

    fn clear(&self) {
        self.resistance.invalidate_all();
        self.main_inductance.invalidate_all();
        self.air_gap_leakage_inductance.invalidate_all();
        self.end_winding_leakage_inductance.invalidate_all();
        self.slot_leakage_inductance.invalidate_all();
        self.winding_factor.invalidate_all();
        self.slot_opening_factor.invalidate_all();
        self.current_to_electric_loading_conversion_factor
            .invalidate_all();
        self.flux_linkage_per_air_gap_flux_density.invalidate_all();
        self.end_winding_half_turn_length.invalidate_all();
    }
}
