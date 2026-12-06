//! This module provides the [`Sleeve`] component and its [`SleeveParams`]. The
//! builder is used as an input to the constructors of
//! [`LinAssembly`](super::LinAssembly) / [`RotAssembly`](super::RotAssembly).

use std::{
    f64::consts::{PI, TAU},
    sync::Arc,
};
use stem_winding::stem_core::LinOrRot;
use stem_winding::stem_core::planar_geo::prelude::*;
use stem_winding::stem_core::prelude::*;
use stem_winding::stem_material::uom::typenum::P2;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg(feature = "serde")]
use serde_mosaic::{deserialize_arc_link, serialize_arc_link};

/// Parameters for a [`Sleeve`]: [`thickness`](SleeveParams::thickness)
/// and [`material`](SleeveParams::material).
///
/// This struct is used as an input to the constructors of
/// [`LinAssembly`](super::LinAssembly) and [`RotAssembly`](super::RotAssembly)
/// to indicate the presence of a sleeve. The actual [`Sleeve`] is built on
/// demand by [`sleeve`](super::AssemblyExt::sleeve).
///
/// The serialized representation of a [`SleeveParams`] looks like that of the
/// following struct:
///
/// ```ignore
/// struct SleeveParams {
///     material: Arc<Material>,
///     thickness: Length,
/// }
/// ```
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "serde")]
/// # {
/// use serde_yaml;
///
/// use stem_machine::prelude::*;
///
/// let str = indoc::indoc! {"
/// material:
///     name: steel
///     relative_permeability: 6000
/// thickness: 1mm
/// "};
///
/// let sleeve: SleeveParams = serde_yaml::from_str(&str).expect("valid input");
/// assert_eq!(sleeve.thickness().get::<millimeter>(), 1.0);
/// # }
/// ```
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SleeveParams {
    #[cfg_attr(
        feature = "serde",
        serde(
            serialize_with = "serialize_arc_link",
            deserialize_with = "deserialize_arc_link"
        )
    )]
    material: Arc<Material>,
    #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_quantity"))]
    #[cfg_attr(feature = "serde", serde(deserialize_with = "deserialize_quantity"))]
    thickness: Length,
}

impl SleeveParams {
    /// Returns a new [`SleeveParams`].
    ///
    /// This function fails if `thickness` is not positive. It is not intended
    /// to use a thickness of 0 m to signal the absence of a sleeve, since the
    /// assembly constructors already take an `Option<SleeveParams>` anyway.
    /// See [`RotAssembly::with_config`](super::RotAssembly::with_config) for an
    /// example where the sleeve is explicitly provided as part of an assembly.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use stem_machine::prelude::*;
    ///
    /// // Successful creation of a builder.
    /// let sleeve_builder = SleeveParams::new(
    ///     Arc::new(Default::default()),
    ///     Length::new::<millimeter>(1.0),
    /// ).expect("valid sleeve");
    /// assert_eq!(sleeve_builder.thickness().get::<millimeter>(), 1.0);
    ///
    /// // Failed creation
    /// assert!(SleeveParams::new(Arc::new(Default::default()), Length::new::<millimeter>(0.0)).is_err());
    /// assert!(SleeveParams::new(Arc::new(Default::default()), Length::new::<millimeter>(-1.0)).is_err());
    /// ```
    pub fn new(material: Arc<Material>, thickness: Length) -> Result<Self, crate::error::Error> {
        let zero_length = Length::new::<meter>(0.0);
        compare_variables::compare_variables!(zero_length < thickness)?;
        return Ok(Self {
            material,
            thickness,
        });
    }

    /// Returns the thickness of the [`Sleeve`] which the builder is going to
    /// create.
    pub fn thickness(&self) -> Length {
        return self.thickness;
    }

    /// Returns the material of the [`Sleeve`] which the builder is going to
    /// create.
    pub fn material(&self) -> &Arc<Material> {
        return &self.material;
    }
}

/**
A sleeve between the air gap and any other component of an assembly.

The sleeve fulfills usually one or both of the following two functions:
- It protects the other components ([`core`](super::AssemblyExt::core),
  [`surface_magnet_assembly`](super::AssemblyExt::surface_magnet_assembly) or
  [`winding`](super::AssemblyExt::winding)) against a medium inside the air gap
- It fixates the components in place. This is commonly done for surface magnets
  of rotary rotors to prevent the magnets from falling of / bursting at high
  speeds due to centrifugal forces.

This struct is created on demand with
[`AssemblyExt::sleeve`](super::AssemblyExt::sleeve) because many of its
properties are defined implicitly by its assembly. The independent parameters
(thickness and material) are provided by [`SleeveParams`].
 */
pub struct Sleeve<'a> {
    sleeve_def: &'a SleeveParams,
    core: CoreRef<'a>,
    surface_magnet_assembly: Option<&'a MagnetAssembly>,
}

impl<'a> Sleeve<'a> {
    /// Returns a new sleeve from its parameter, the core and the surface magnet
    /// assembly.
    pub(crate) fn new(
        sleeve_def: &'a SleeveParams,
        core: CoreRef<'a>,
        surface_magnet_assembly: Option<&'a MagnetAssembly>,
    ) -> Self {
        Self {
            sleeve_def,
            core,
            surface_magnet_assembly,
        }
    }

    /// Returns the independent parameters of the sleeve.
    pub fn params(&self) -> &SleeveParams {
        &self.sleeve_def
    }

    /// Returns the thickness of the sleeve.
    ///
    /// This parameter is guaranteed to be positive, see [`SleeveParams::new`].
    pub fn thickness(&self) -> Length {
        self.sleeve_def.thickness
    }

    /// Returns the material of the sleeve.
    pub fn material(&self) -> &Arc<Material> {
        &self.sleeve_def.material
    }

    /// Returns the axial length of the sleeve.
    ///
    /// This value is equal to the axial length of the underlying
    /// [`core`](Sleeve::core).
    pub fn axial_length(&self) -> Length {
        self.core.axial_length()
    }

    /// Returns a reference to the underlying core.
    pub fn core(&self) -> CoreRef<'a> {
        self.core
    }

    /// Returns the air gap length of the sleeve.
    ///
    /// If the underlying [`core`](Sleeve::core) is linear (linear assembly),
    /// this value is equal to [`CoreExt::air_gap_length`]. For a rotary
    /// assembly, the air gap length is `2 * π * r_ag`, where `r_ag` is
    /// [`RotAssembly::air_gap_radius`](super::RotAssembly::air_gap_radius).
    pub fn air_gap_length(&self) -> Length {
        match self.core {
            CoreRef::Lin(core) => return core.air_gap_length(),
            CoreRef::Rot(core) => {
                super::air_gap_radius(core, self.surface_magnet_assembly, Some(&self.sleeve_def))
                    * TAU
            }
        }
    }

    /// Returns the cross-section surface area of the sleeve.
    pub fn surface_area(&self) -> Area {
        match self.core {
            CoreRef::Lin(core) => return self.thickness() * core.width(),
            CoreRef::Rot(core) => {
                let ag_radius = core.air_gap_radius();
                let area_ag_circle = PI * ag_radius.powi(P2::new());
                let (inner, outer) = if core.is_outer() {
                    let inner = PI * (ag_radius - self.thickness()).powi(P2::new());
                    (inner, area_ag_circle)
                } else {
                    let outer = PI * (ag_radius + self.thickness()).powi(P2::new());
                    (area_ag_circle, outer)
                };
                return outer - inner;
            }
        }
    }

    /// Returns the volume of the sleeve.
    ///
    /// This is the [`surface_area`](Sleeve::surface_area) times the
    /// [`axial_length`](Sleeve::axial_length) of the sleeve.
    pub fn volume(&self) -> Volume {
        return self.surface_area() * self.axial_length();
    }

    /// Returns whether the sleeve is linear or rotary.
    ///
    /// This is equal to [`self.core().lin_or_rot()`](CoreExt::lin_or_rot).
    pub fn lin_or_rot(&self) -> LinOrRot {
        return self.core.lin_or_rot();
    }

    /// Returns the cross-sectional shape of the sleeve.
    ///
    /// For a linear sleeve, this is a rectangle. For a rotary sleeve, this is
    /// a hollow cylinder with the [`Sleeve::thickness`].
    pub fn shape(&self) -> planar_geo::prelude::Shape {
        match self.core {
            CoreRef::Lin(lin_core) => {
                let width = lin_core.width().get::<meter>();
                let magnet_height = self
                    .surface_magnet_assembly
                    .as_ref()
                    .map(|m| m.magnet().shape().bounding_box().height())
                    .unwrap_or_default();
                let sleeve_height = self.thickness().get::<meter>();

                let contour = Contour::rectangle(
                    [0.0, -magnet_height],
                    [width, -(magnet_height + sleeve_height)],
                );
                return Shape::new(vec![contour])
                    .expect("dimensions are nonzero (checked at construction time)");
            }
            CoreRef::Rot(rot_core) => {
                let ag_radius = super::air_gap_radius(
                    rot_core,
                    self.surface_magnet_assembly,
                    Some(&self.sleeve_def),
                );
                let (inner_radius, outer_radius) = if rot_core.is_outer() {
                    (ag_radius, ag_radius + self.thickness())
                } else {
                    (ag_radius - self.thickness(), ag_radius)
                };

                let inner: Segment = ArcSegment::circle([0.0, 0.0], inner_radius.get::<meter>())
                    .expect("radius is nonzero (checked at construction time)")
                    .into();

                let outer: Segment = ArcSegment::circle([0.0, 0.0], outer_radius.get::<meter>())
                    .expect("radius is nonzero (checked at construction time)")
                    .into();

                return Shape::new(vec![outer.into(), inner.into()])
                    .expect("polysegments form valid shape (checked at construction time)");
            }
        }
    }

    /// Returns the [`shape`](Sleeve::shape) together with a [`Style`] wrapped
    /// in a [`Drawable`].
    ///
    /// The background of the shape is a yellow-orange tone. See
    /// [`AssemblyExt::drawables`](super::AssemblyExt::drawables) for an
    /// example.
    #[cfg(feature = "cairo")]
    pub fn drawable(&self) -> Drawable {
        let mut style = Style::default();
        style.background_color = Color {
            r: 1.0,
            g: 0.7,
            b: 0.0,
            a: 1.0,
        };
        let shape = self.shape();
        return Drawable::new(shape, style);
    }

    /// Returns the mass of the sleeve.
    ///
    /// This is the [`volume`](Sleeve::volume) times the
    /// [`mass_density`](Material::mass_density) of its
    /// [`material`](Sleeve::material).
    pub fn mass(&self) -> VarQuantity<Mass> {
        VarQuantity::from(self.volume()) * self.material().mass_density()
    }
}
