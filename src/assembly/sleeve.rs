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

/**
Simple model of a sleeve between the stator / rotor and the air gap which is defined by its thickness and material
Other parameters like e.g. its axial length are derived the component it is attached to.
 */
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename = "Sleeve"))]
pub struct SleeveDef {
    #[cfg_attr(
        feature = "serde",
        serde(
            serialize_with = "serialize_arc_link",
            deserialize_with = "deserialize_arc_link"
        )
    )]
    material: Arc<Material>,
    #[cfg_attr(feature = "serde", serde(deserialize_with = "deserialize_quantity"))]
    thickness: Length,
}

impl SleeveDef {
    pub fn new(material: Arc<Material>, thickness: Length) -> Result<Self, crate::error::Error> {
        let zero_length = Length::new::<meter>(0.0);
        compare_variables::compare_variables!(zero_length < thickness)?;
        return Ok(Self {
            material,
            thickness,
        });
    }

    pub fn thickness(&self) -> Length {
        return self.thickness;
    }

    pub fn material(&self) -> &Arc<Material> {
        return &self.material;
    }
}

pub struct Sleeve<'a> {
    sleeve_def: &'a SleeveDef,
    core: CoreRef<'a>,
    surface_magnet_assembly: Option<&'a MagnetAssembly>,
}

impl<'a> Sleeve<'a> {
    pub(crate) fn new(
        sleeve_def: &'a SleeveDef,
        core: CoreRef<'a>,
        surface_magnet_assembly: Option<&'a MagnetAssembly>,
    ) -> Self {
        Self {
            sleeve_def,
            core,
            surface_magnet_assembly,
        }
    }

    pub fn definition(&self) -> &SleeveDef {
        &self.sleeve_def
    }

    pub fn thickness(&self) -> Length {
        self.sleeve_def.thickness
    }

    pub fn material(&self) -> &Arc<Material> {
        &self.sleeve_def.material
    }

    pub fn axial_length(&self) -> Length {
        self.core.axial_length()
    }

    pub fn core(&self) -> CoreRef<'a> {
        self.core
    }

    /**
    Return the air gap width of the sleeve
     */
    pub fn air_gap_width(&self) -> Length {
        match self.core {
            CoreRef::Lin(core) => return core.width(),
            CoreRef::Rot(core) => {
                super::air_gap_radius(core, self.surface_magnet_assembly, Some(&self.sleeve_def))
                    * TAU
            }
        }
    }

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

    pub fn volume(&self) -> Volume {
        return self.surface_area() * self.axial_length();
    }

    pub fn lin_or_rot(&self) -> LinOrRot {
        return self.core.lin_or_rot();
    }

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

    pub fn mass(&self) -> VarQuantity<Mass> {
        VarQuantity::from(self.volume()) * self.material().mass_density()
    }
}
