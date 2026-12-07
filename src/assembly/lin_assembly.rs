//! This module provides [`LinAssembly`] - a stator or rotor assembly for linear
//! machines. See [crate::assembly] for details.

use std::{num::NonZeroU16, sync::Arc};

use compare_variables::{Comparison, compare_variables};
use stem_winding::prelude::*;

use planar_geo::prelude::{BoundingBox, ToBoundingBox};

use super::{AssemblyConstCache, Sleeve, SleeveParams};
use crate::{
    assembly::{AssemblyConfig, AssemblyExt},
    error::Error,
    private,
};

#[cfg(feature = "caching")]
use super::AssemblyMapCache;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/**
A stator or rotor assembly for a
[linear electric machine](crate::machine::LinMachine).

A [`LinAssembly`] is composed of a [`LinCore`] and the following optional
components:
- A winding [`Winding`] mounted inside or on the core
- A surface [`MagnetAssembly`] mounted on the air gap surface of the core.
- A [`Sleeve`] covering the air gap.

It can also have interior magnets inside its [`LinCore`], see
[`CoreExt::interior_magnet_assemblies`] for details.

[`LinAssembly`] implements the [`AssemblyExt`], which provides methods for
accessing the components or calculating properties like the
[`mass`](AssemblyExt::mass) of the assembly or the
[`resistance`](AssemblyExt::resistance) of its
[`winding`](AssemblyExt::winding). The high-level concept of assemblies is
explained in the trait-level documentation; the remainder of this docstring will
cover the specifics of [`LinAssembly`].

# Coordinate systems and dimensions

The following image shows the stator and rotor assemblies of a linear machine
in their common coordinate system. The stator consists of a slotted core where
a [`winding`](AssemblyExt::winding) has been inserted, while the rotor assembly
has a [`surface_magnet_assembly`](AssemblyExt::surface_magnet_assembly) which is
covered by a [`sleeve`](AssemblyExt::sleeve).

 */
#[doc = ""]
#[cfg_attr(
    feature = "doc-images",
    doc = "![Coordinate systems and dimensions of a linear machine][linear_machine_defs]"
)]
#[cfg_attr(
    not(feature = "doc-images"),
    doc = "**Doc images not enabled**. Compile docs with
    `cargo doc --features 'doc-images'` and Rust version >= 1.54."
)]
#[cfg_attr(
    feature = "doc-images",
    embed_doc_image::embed_doc_image("linear_machine_defs", "docs/img/linear_machine_defs.svg")
)]
/**

The shared cartesian coordinate system has its origin at the corner of the air
gap surface and the left edge of the stator core. The stator core extents in
positive y-direction, the air gap surface is oriented along the x-axis. As
explained in the [`AssemblyExt`] documentation, the
[`components`](AssemblyExt::components) of the rotor assembly are given in the
stator coordinate system. See [`AssemblyExt::is_stator`] for details.

The image also shows the reference axis of the [`LinCore`] as well as the
[`CoreExt::first_slot_offset`], [`CoreExt::first_slot_to_d_axis`] and
[`CoreExt::d_axis_offset`] dimensions. Similarly, the reference axis of the
[`Winding`] along with the positions of its
[magnetic axes](Winding::magnetic_axis) is shown. Lastly, the d- and q-axes of
the rotor core are visible as dash-dotted lines.

The [`core_air_gap`](AssemblyExt::core_air_gap) is the distance between the
magnetic cores of stator and rotor, whereas the
[`geometric_air_gap`](crate::machine::MachineExt::geometric_air_gap) is the
actual free space between stator and rotor.

# Construction

A [`LinAssembly`] can be constructed from a [`LinAssemblyBuilder`] struct using
its [`TryFrom`] implementation. A conversion back to the builder is also
possible, because [`LinAssemblyBuilder`] implements [`From<LinAssembly>`].

Furthermore, the static convenience methods [`LinAssembly::new`] and
[`LinAssembly::with_config`] are available, which avoid the explicit
construction of a builder. Regardless of the chosen approach, a variety of
checks is performed during assembly. See the documentation of
[`LinAssembly::with_config`] for details.

# Serialization and deserialization

This struct can be directly deserialized from the serialized form of a
[`LinAssemblyBuilder`]. Likewise, serializing a [`LinAssembly`] returns the
serialized form of a [`LinAssemblyBuilder`].

Many of the fields can be elided during deserialization; they are then filled in
by reasonable defaults. See [`LinAssemblyBuilder`] and [`AssemblyConfig`] for
details.

```
# #[cfg(all(feature = "serde", feature = "caching"))]
# {
use std::{num::NonZeroU16, sync::Arc};
use serde_yaml;

use stem_machine::prelude::*;

let str = indoc::indoc! {"
core:
    height: 20 mm
    width: 100 mm
    axial_length: 100 mm
    axial_coil_overhang: 0 mm
    skew_angle: 0
    iron_fill_factor: 1
    material:
        name: lamination
        relative_permeability: 6000
    pole_pairs: 2
    air_gap:
        PlainAirGap:
            air_gap_winding_height: 0 mm
            winding_coverage: 0
            num_segments: 1
            starts_in_slot_middle: true
            slots: 0
config:
    core_air_gap: 1 mm
    is_stator: false
    enable_caching: true
"};

let assembly: LinAssembly = serde_yaml::from_str(&str).expect("valid input");

// core_air_gap was provided, but effective_air_gap wasn't -> default value of infinity.
assert_eq!(assembly.core_air_gap().get::<millimeter>(), 1.0);
assert!(assembly.effective_air_gap().get::<millimeter>().is_infinite());

// Assembly was specified as a rotor (default is stator)
assert!(!assembly.is_stator());

// Caching was enabled (default would be a disabled cache since the assembly has no winding)
assert!(assembly.caching_enabled());
# }
```
*/
#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(into = "LinAssemblyBuilder"))]
#[cfg_attr(feature = "serde", serde(try_from = "LinAssemblyBuilder"))]
pub struct LinAssembly {
    core: LinCore,
    winding: Option<Arc<dyn Winding>>,
    surface_magnet_assembly: Option<MagnetAssembly>,
    sleeve: Option<SleeveParams>,
    config: AssemblyConfig,
    const_cache: AssemblyConstCache,
    #[cfg(feature = "caching")]
    map_cache: Option<AssemblyMapCache>,
}

impl LinAssembly {
    /**
    Constructs a new [`LinAssembly`].

    This is a convenience wrapper around [`LinAssembly::with_config`], where the
    default value is used for the [`AssemblyConfig`] argument. See its docstring
    for details.
     */
    pub fn new(
        core: LinCore,
        winding: Option<Arc<dyn Winding>>,
        surface_magnet_assembly: Option<MagnetAssembly>,
        sleeve: Option<SleeveParams>,
    ) -> Result<Self, Error> {
        Self::with_config(
            core,
            winding,
            surface_magnet_assembly,
            sleeve,
            Default::default(),
        )
    }

    /**
    Constructs a new [`LinAssembly`] with the given [`AssemblyConfig`].

    During creation, the following invariants must be upheld:
    - The individual components (core, surface magnets etc.) must not collide.
      This is checked with [`CoreExt::assembly_check`], using the
      [`AssemblyConfig::epsilon`] and [`AssemblyConfig::max_relative`]
      tolerances respectively.
    - If a [`Winding`] is passed, the number of pole pairs and slots of winding
      and core must match.
    - [`AssemblyConfig::core_air_gap`] and [`AssemblyConfig::effective_air_gap`]
      must not be negative.

    The config also sets the role of the assembly
    ([`AssemblyConfig::is_stator`])
    and can be used to customize the caching behavior
    ([`AssemblyConfig::enable_caching`]) if the `caching` feature is enabled.

    The [`TryFrom<LinAssemblyBuilder>`] implementation of [`LinAssembly`] uses
    [`LinAssembly::with_config`] under the hood, meaning that the checks
    outlined above are performed as well. Likewise, [`LinAssembly::new`] is
    checked in the same manner, using the default tolerance values.

    # Examples

    The following snippet shows both a successful and a failed assembly due to a
    collision.

    ```
    use std::{num::NonZeroU16, sync::Arc};

    use stem_machine::prelude::*;

    let mut config = AssemblyConfig::default();
    config.core_air_gap = Length::new::<millimeter>(1.0);

    let core = LinCore::new(LinCoreBuilder {
        axial_length: Length::new::<millimeter>(165.0),
        axial_coil_overhang: Length::new::<millimeter>(0.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: Arc::new(Material::default()),
        pole_pairs: NonZeroU16::new(5).expect("not zero"),
        air_gap: Box::new(PlainAirGap::with_num_segments(0)),
        flux_barrier: None,
        height: Length::new::<millimeter>(10.0),
        width: Length::new::<millimeter>(200.0),
    }).expect("valid core");

    let sleeve = SleeveParams::new(
        Arc::new(Material::default()),
        Length::new::<millimeter>(2.0),
    ).expect("valid sleeve");

    // Assembly attempt with a block magnet. This succeeds, because the block
    // magnet can be mounted on the planar air gap surface of the core.
    let block_magnet = BlockMagnet::new(
        Length::new::<millimeter>(20.0),
        Length::new::<millimeter>(8.0),
        Length::new::<millimeter>(5.0),
        Length::new::<millimeter>(0.0),
        Arc::new(Material::default()),
    ).expect("valid magnet");
    let block_surface_magnet_assembly = MagnetAssembly::new(
        block_magnet,
        1.try_into().expect("not zero"),
        2.try_into().expect("not zero"),
    );
    let assembly = LinAssembly::with_config(
        core.clone(),
        None, // winding
        Some(block_surface_magnet_assembly),
        Some(sleeve.clone()),
        config.clone()
    ).expect("conditions fulfilled");
    assert_eq!(assembly.core_air_gap(), Length::new::<millimeter>(1.0));

    // Assembly attempt with an arced magnet. This fails, because the curved inner
    // surface of the arced magnet cannot be mounted on the planar air gap surface.
    let arc_magnet = ArcParallelMagnet::new(
        Length::new::<millimeter>(165.0),
        Length::new::<millimeter>(50.0),
        Length::new::<millimeter>(60.0),
        Length::new::<millimeter>(10.0),
        1.0.into(),
        Arc::new(Material::default())
    ).expect("valid magnet");
    let arc_surface_magnet_assembly = MagnetAssembly::new(
        arc_magnet,
        1.try_into().expect("not zero"),
        2.try_into().expect("not zero"),
    );
    assert!(LinAssembly::with_config(
        core,
        None, // winding
        Some(arc_surface_magnet_assembly),
        Some(sleeve),
        config
    ).is_err());
    ```
    */
    pub fn with_config(
        core: LinCore,
        winding: Option<Arc<dyn Winding>>,
        surface_magnet_assembly: Option<MagnetAssembly>,
        sleeve: Option<SleeveParams>,
        config: AssemblyConfig,
    ) -> Result<Self, Error> {
        let coil_layout = if let Some(wdg) = winding.as_ref() {
            // Check if the core is windable
            if !core.is_windable() {
                return Err(Error::CoreNotWindable);
            }

            let pole_pairs_core = core.pole_pairs().get();
            let pole_pairs_winding = wdg.pole_pairs().get();
            compare_variables!(pole_pairs_core == pole_pairs_winding)?;

            // If the core is slotted, check if the number of core slots corresponds to the
            // number of winding slots
            if core.slotted() {
                let slots_core = core.slots();
                let slots_winding = wdg.slots().get();
                compare_variables!(slots_core == slots_winding)?;
            }
            wdg.coil_layout()
        } else {
            CoilLayout::Single
        };

        // Collision check
        core.assembly_check(
            &coil_layout,
            surface_magnet_assembly.as_ref(),
            config.epsilon,
            config.max_relative,
        )?;

        let const_cache = AssemblyConstCache::new(
            core.as_core_ref(),
            sleeve
                .as_ref()
                .map(|s| Sleeve::new(&s, core.as_core_ref(), surface_magnet_assembly.as_ref())),
            winding.as_deref(),
            surface_magnet_assembly.as_ref(),
        );

        #[cfg(feature = "caching")]
        let map_cache = match winding.as_ref() {
            Some(wdg) => Some(AssemblyMapCache::new(
                wdg.phases().get().into(),
                wdg.slots().get().into(),
                wdg.layers().get().into(),
            )),
            None => None,
        };

        let mut assembly = Self {
            core,
            winding,
            surface_magnet_assembly,
            sleeve,
            const_cache,
            #[cfg(feature = "caching")]
            map_cache,
            config,
        };

        assembly.set_core_air_gap(assembly.config.core_air_gap)?;
        assembly.set_effective_air_gap(assembly.config.effective_air_gap)?;

        #[cfg(feature = "caching")]
        if let Some(enable) = assembly.config.enable_caching {
            assembly.enable_caching(enable);
        }

        Ok(assembly)
    }

    /// Sets the role of the component (stator or rotor).
    ///
    /// See [`AssemblyExt::is_stator`] for details and examples.
    pub fn set_is_stator(&mut self, is_stator: bool) {
        self.config.is_stator = is_stator;
    }

    /// Enables / disables caching.
    ///
    /// This function enables / disables caching for some [`AssemblyExt`]
    /// methods like [`AssemblyExt::resistance`]. See the
    /// [module-level documentation](crate::assembly) for details.
    ///
    /// Only available if the `caching` feature is enabled.
    #[cfg(feature = "caching")]
    pub fn enable_caching(&mut self, enable: bool) {
        if enable {
            self.map_cache = Some(AssemblyMapCache::new(
                super::AssemblyExt::phases(self).into(),
                super::AssemblyExt::slots(self).into(),
                self.winding()
                    .map(|wdg| wdg.layers().get().into())
                    .unwrap_or_default(),
            ));
        } else {
            self.map_cache = None;
        }
    }

    /// Sets a new core air gap.
    ///
    /// This function sets a new value for the [`AssemblyConfig::core_air_gap`]
    /// field (which is returned by [`AssemblyExt::core_air_gap`]). Fails if the
    /// new value is negative.
    ///
    /// See [`AssemblyExt::core_air_gap`] for details.
    pub fn set_core_air_gap(&mut self, core_air_gap: Length) -> Result<(), Comparison<Length>> {
        let zero = Length::new::<meter>(0.0);
        compare_variables!(core_air_gap >= zero)?;
        self.config.core_air_gap = core_air_gap;

        #[cfg(feature = "caching")]
        {
            // Setting a new air gap invalidates the cache
            self.map_cache.as_ref().inspect(|c| c.clear());
        }

        Ok(())
    }

    /// Sets a new effective air gap.
    ///
    /// This function sets a new value for the
    /// [`AssemblyConfig::effective_air_gap`] field (which is returned by
    /// [`AssemblyExt::effective_air_gap`]). Fails if the new value is
    /// negative.
    ///
    /// See [`AssemblyExt::effective_air_gap`] for details.
    pub fn set_effective_air_gap(
        &mut self,
        effective_air_gap: Length,
    ) -> Result<(), Comparison<Length>> {
        let zero = Length::new::<meter>(0.0);
        compare_variables!(effective_air_gap >= zero)?;
        self.config.effective_air_gap = effective_air_gap;

        #[cfg(feature = "caching")]
        {
            // Setting a new air gap invalidates the cache
            self.map_cache.as_ref().inspect(|c| c.clear());
        }

        Ok(())
    }
}

impl private::Sealed for LinAssembly {}

impl ToBoundingBox for LinAssembly {
    fn bounding_box(&self) -> BoundingBox {
        let width = self.core.width().get::<meter>();
        let core_height = self.core.height().get::<meter>();
        let magnet_height = self
            .surface_magnet_assembly
            .as_ref()
            .map(|m| m.magnet().shape().bounding_box().height())
            .unwrap_or_default();
        let sleeve_height = self
            .sleeve()
            .map(|s| s.thickness().get::<meter>())
            .unwrap_or_default();
        if self.is_stator() {
            BoundingBox::new(0.0, width, -(magnet_height + sleeve_height), core_height)
        } else {
            let core_air_gap = self.core_air_gap().get::<meter>();
            let core_air_gap = if core_air_gap.is_normal() {
                core_air_gap
            } else {
                0.0
            };
            BoundingBox::new(
                0.0,
                width,
                -core_air_gap - core_height,
                -core_air_gap + magnet_height + sleeve_height,
            )
        }
    }
}

impl super::AssemblyExt for LinAssembly {
    type Core<'a> = &'a LinCore;

    fn core(&self) -> Self::Core<'_> {
        &self.core
    }

    fn core_ref<'a>(&'a self) -> CoreRef<'a> {
        self.core.as_core_ref()
    }

    fn winding(&self) -> Option<&dyn Winding> {
        self.winding.as_ref().map(|w| &**w)
    }

    fn interior_magnet_assemblies(&self) -> &[MagnetAssembly] {
        self.core().interior_magnet_assemblies()
    }

    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly> {
        self.surface_magnet_assembly.as_ref()
    }

    fn sleeve<'a>(&'a self) -> Option<super::Sleeve<'a>> {
        self.sleeve
            .as_ref()
            .map(|s| Sleeve::new(s, self.core().as_core_ref(), self.surface_magnet_assembly()))
    }

    fn config(&self) -> &AssemblyConfig {
        &self.config
    }

    fn pole_coverage(&self) -> f64 {
        self.const_cache.pole_coverage
    }

    fn core_mass(&self) -> &VarQuantity<Mass> {
        &self.const_cache.core_mass
    }

    fn sleeve_mass(&self) -> &VarQuantity<Mass> {
        &self.const_cache.sleeve_mass
    }

    fn winding_mass(&self) -> &VarQuantity<Mass> {
        &self.const_cache.winding_mass
    }

    fn surface_magnets_mass(&self) -> &VarQuantity<Mass> {
        &self.const_cache.surface_magnets_mass
    }

    fn interior_magnets_mass(&self) -> &VarQuantity<Mass> {
        &self.const_cache.interior_magnets_mass
    }

    fn is_symmetric(&self) -> bool {
        self.const_cache.is_symmetric
    }

    fn pole_pairs(&self) -> NonZeroU16 {
        self.const_cache.pole_pairs
    }

    fn slots(&self) -> u16 {
        self.const_cache.slots
    }

    fn phases(&self) -> u16 {
        self.const_cache.phases
    }

    fn num_surface_magnets(&self) -> usize {
        self.const_cache.num_surface_magnets
    }

    fn flux_linkage_per_air_gap_flux_density(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> Area {
        self.winding()
            .map(|wdg| {
                let calculate = || {
                    wdg.flux_linkage_per_air_gap_flux_density(
                        self.core().as_core_ref(),
                        phase,
                        spatial_order,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
                    let key = super::PhaseSpatialOrderKey {
                        phase,
                        spatial_order,
                    };
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.flux_linkage_per_air_gap_flux_density.get(key),
                        |cache, key, value| {
                            cache
                                .flux_linkage_per_air_gap_flux_density
                                .insert(key, value)
                        },
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn current_to_electric_loading_conversion_factor(&self, phase: NonZeroU16) -> ReciprocalLength {
        self.winding()
            .map(|wdg| {
                let calculate = || {
                    stem_winding::winding::current_to_electric_loading_conversion_factor(
                        wdg.series_turns_per_phase_float(phase),
                        wdg.phases().get(),
                        self.core().air_gap_length(),
                    )
                };

                #[cfg(feature = "caching")]
                {
                    let key = phase.get();
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.current_to_electric_loading_conversion_factor.get(key),
                        |cache, key, value| {
                            cache
                                .current_to_electric_loading_conversion_factor
                                .insert(key, value)
                        },
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn slot_opening_factor(&self, spatial_order: SpatialOrder) -> f64 {
        let calculate = || self.core().slot_opening_factor(spatial_order);

        #[cfg(feature = "caching")]
        {
            let key = spatial_order;
            crate::cached(
                key,
                self.map_cache.as_ref(),
                |cache, key| cache.slot_opening_factor.get(key),
                |cache, key, value| cache.slot_opening_factor.insert(key, value),
                calculate,
            )
        }
        #[cfg(not(feature = "caching"))]
        {
            calculate()
        }
    }

    fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64 {
        self.winding()
            .map(|wdg| {
                let calculate = || {
                    wdg.effective_winding_factor(
                        self.core().as_core_ref(),
                        phase,
                        spatial_order,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
                    let key = super::PhaseSpatialOrderKey {
                        phase,
                        spatial_order,
                    };
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.winding_factor.get(key),
                        |cache, key, value| cache.winding_factor.insert(key, value),
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn end_winding_half_turn_length(&self, zone: Zone) -> Length {
        self.winding()
            .map(|wdg| {
                let calculate =
                    || wdg.end_winding_half_turn_length(self.core().as_core_ref(), zone);

                #[cfg(feature = "caching")]
                {
                    let key = zone;
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.end_winding_half_turn_length.get(key),
                        |cache, key, value| cache.end_winding_half_turn_length.insert(key, value),
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn resistance(&self, phase: NonZeroU16) -> VarQuantity<ElectricalResistance> {
        self.winding()
            .map(|wdg| {
                let calculate = || wdg.resistance(self.core().as_core_ref(), phase);

                #[cfg(feature = "caching")]
                {
                    let key = phase.get();
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.resistance.get(key),
                        |cache, key, value| cache.resistance.insert(key, value),
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn main_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        self.winding()
            .map(|wdg| {
                let calculate = || {
                    wdg.main_inductance(
                        self.core().as_core_ref(),
                        phase,
                        spatial_order,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
                    let key = super::PhaseSpatialOrderKey {
                        phase,
                        spatial_order,
                    };
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.main_inductance.get(key),
                        |cache, key, value| cache.main_inductance.insert(key, value),
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn air_gap_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        self.winding()
            .map(|wdg| {
                let calculate = || {
                    wdg.air_gap_leakage_inductance(
                        self.core().as_core_ref(),
                        phase,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
                    let key = phase.get();
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.air_gap_leakage_inductance.get(key),
                        |cache, key, value| cache.air_gap_leakage_inductance.insert(key, value),
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn end_winding_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        self.winding()
            .map(|wdg| {
                let calculate = || {
                    wdg.end_winding_leakage_inductance(
                        self.core().as_core_ref(),
                        phase,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
                    let key = phase.get();
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.end_winding_leakage_inductance.get(key),
                        |cache, key, value| cache.end_winding_leakage_inductance.insert(key, value),
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn slot_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        self.winding()
            .map(|wdg| {
                let calculate = || {
                    wdg.slot_leakage_inductance(
                        self.core().as_core_ref(),
                        phase,
                        self.effective_air_gap(),
                    )
                };

                #[cfg(feature = "caching")]
                {
                    let key = phase.get();
                    crate::cached(
                        key,
                        self.map_cache.as_ref(),
                        |cache, key| cache.slot_leakage_inductance.get(key),
                        |cache, key, value| cache.slot_leakage_inductance.insert(key, value),
                        calculate,
                    )
                }
                #[cfg(not(feature = "caching"))]
                {
                    calculate()
                }
            })
            .unwrap_or_default()
    }

    fn as_assembly_ref(&self) -> super::AssemblyRef<'_> {
        super::AssemblyRef::Lin(self)
    }

    #[cfg(feature = "caching")]
    fn caching_enabled(&self) -> bool {
        self.map_cache.is_some()
    }
}

impl<'a> private::Sealed for &'a LinAssembly {}

impl<'a> ToBoundingBox for &'a LinAssembly {
    fn bounding_box(&self) -> BoundingBox {
        (*self).bounding_box()
    }
}

impl<'a> super::AssemblyExt for &'a LinAssembly {
    type Core<'b>
        = &'b LinCore
    where
        Self: 'b;

    fn core(&self) -> Self::Core<'_> {
        (*self).core()
    }

    fn core_ref<'b>(&'b self) -> CoreRef<'b> {
        self.core.as_core_ref()
    }

    fn winding(&self) -> Option<&dyn Winding> {
        (*self).winding()
    }

    fn interior_magnet_assemblies(&self) -> &[MagnetAssembly] {
        (*self).interior_magnet_assemblies()
    }

    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly> {
        (*self).surface_magnet_assembly()
    }

    fn sleeve<'sleeve>(&'sleeve self) -> Option<Sleeve<'sleeve>> {
        (*self).sleeve()
    }

    fn config(&self) -> &AssemblyConfig {
        (*self).config()
    }

    fn pole_coverage(&self) -> f64 {
        (*self).pole_coverage()
    }

    fn core_mass(&self) -> &VarQuantity<Mass> {
        (*self).core_mass()
    }

    fn sleeve_mass(&self) -> &VarQuantity<Mass> {
        (*self).sleeve_mass()
    }

    fn winding_mass(&self) -> &VarQuantity<Mass> {
        (*self).winding_mass()
    }

    fn surface_magnets_mass(&self) -> &VarQuantity<Mass> {
        (*self).surface_magnets_mass()
    }

    fn interior_magnets_mass(&self) -> &VarQuantity<Mass> {
        (*self).interior_magnets_mass()
    }

    fn is_symmetric(&self) -> bool {
        (*self).is_symmetric()
    }

    fn pole_pairs(&self) -> NonZeroU16 {
        (*self).pole_pairs()
    }

    fn slots(&self) -> u16 {
        (*self).slots()
    }

    fn phases(&self) -> u16 {
        (*self).phases()
    }

    fn num_surface_magnets(&self) -> usize {
        (*self).num_surface_magnets()
    }

    fn flux_linkage_per_air_gap_flux_density(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> Area {
        (*self).flux_linkage_per_air_gap_flux_density(phase, spatial_order)
    }

    fn current_to_electric_loading_conversion_factor(&self, phase: NonZeroU16) -> ReciprocalLength {
        (*self).current_to_electric_loading_conversion_factor(phase)
    }

    fn slot_opening_factor(&self, spatial_order: SpatialOrder) -> f64 {
        (*self).slot_opening_factor(spatial_order)
    }

    fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64 {
        (*self).winding_factor(phase, spatial_order)
    }

    fn end_winding_half_turn_length(&self, zone: Zone) -> Length {
        (*self).end_winding_half_turn_length(zone)
    }

    fn resistance(&self, phase: NonZeroU16) -> VarQuantity<ElectricalResistance> {
        (*self).resistance(phase)
    }

    fn main_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        (*self).main_inductance(phase, spatial_order)
    }

    fn air_gap_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        (*self).air_gap_leakage_inductance(phase)
    }

    fn end_winding_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        (*self).end_winding_leakage_inductance(phase)
    }

    fn slot_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        (*self).slot_leakage_inductance(phase)
    }

    fn coil_properties_at<'assembly>(
        &'assembly self,
        zone: Zone,
    ) -> Option<CoilProperties<'assembly>> {
        (*self).coil_properties_at(zone)
    }

    fn as_assembly_ref(&self) -> super::AssemblyRef<'_> {
        super::AssemblyRef::Lin(*self)
    }

    #[cfg(feature = "caching")]
    fn caching_enabled(&self) -> bool {
        (*self).caching_enabled()
    }
}

/**
A builder struct for a [`LinAssembly`].

This struct can be (fallibly) converted into an [`LinAssembly`] via its
[`TryFrom`] / [`TryInto`] implementation. The conversion uses
[`LinAssembly::with_config`] and can fail for the reasons outlined in the
documentation of that method. A [`LinAssembly`] can also infallibly converted
back into a builder with [`From`] / [`Into`].

This struct is also used as an intermediate step during serialization /
deserialization of a [`LinAssembly`]: The data is first deserialized into a
[`LinAssemblyBuilder`], which is then converted into a [`LinAssembly`].
Likewise, serializing a [`LinAssembly`] means converting it into a
[`LinAssemblyBuilder`] and then serializing the builder. The name of the
serialized struct is still "LinAssembly"!

# Examples

```
use std::{num::NonZeroU16, sync::Arc};

use stem_machine::prelude::*;

let mut config = AssemblyConfig::default();
config.core_air_gap = Length::new::<millimeter>(1.0);

let core = LinCore::new(LinCoreBuilder {
    axial_length: Length::new::<millimeter>(165.0),
    axial_coil_overhang: Length::new::<millimeter>(0.0),
    skew_angle: 0.0,
    iron_fill_factor: 0.95,
    material: Arc::new(Material::default()),
    pole_pairs: NonZeroU16::new(5).expect("not zero"),
    air_gap: Box::new(PlainAirGap::with_num_segments(0)),
    flux_barrier: None,
    height: Length::new::<millimeter>(10.0),
    width: Length::new::<millimeter>(200.0),
}).expect("valid core");

let sleeve = SleeveParams::new(
    Arc::new(Material::default()),
    Length::new::<millimeter>(2.0),
).expect("valid sleeve");

let magnet = BlockMagnet::new(
    Length::new::<millimeter>(20.0),
    Length::new::<millimeter>(8.0),
    Length::new::<millimeter>(5.0),
    Length::new::<millimeter>(0.0),
    Arc::new(Material::default()),
).expect("valid magnet");
let surface_magnet_assembly = MagnetAssembly::new(
    magnet,
    1.try_into().expect("not zero"),
    2.try_into().expect("not zero"),
);

let builder = LinAssemblyBuilder {
    core,
    winding: None,
    surface_magnet_assembly: Some(surface_magnet_assembly),
    sleeve: Some(sleeve),
    config
};

let assembly = LinAssembly::try_from(builder).expect("conditions fulfilled");
assert_eq!(assembly.core_air_gap(), Length::new::<millimeter>(1.0));
```
 */
#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(rename = "LinAssembly"))]
pub struct LinAssemblyBuilder {
    /// The core of the assembly.
    pub core: LinCore,
    /// The winding of the assembly, if it has one. Defaults to `None` if not
    /// provided during deserialization.
    #[cfg_attr(feature = "serde", serde(default))]
    pub winding: Option<Arc<dyn Winding>>,
    /// The surface magnet assembly of the assembly, if it has one. Defaults to
    /// `None` if not provided during deserialization.
    #[cfg_attr(feature = "serde", serde(default))]
    pub surface_magnet_assembly: Option<MagnetAssembly>,
    /// The sleeve of the assembly, if it has one. Defaults to `None` if not
    /// provided during deserialization.
    #[cfg_attr(feature = "serde", serde(default))]
    pub sleeve: Option<SleeveParams>,
    /// The configuration of the assembly. Defaults to `AssemblyConfig::default`
    /// if not provided during deserialization.
    #[cfg_attr(feature = "serde", serde(default))]
    pub config: AssemblyConfig,
}

impl From<LinAssembly> for LinAssemblyBuilder {
    fn from(value: LinAssembly) -> Self {
        Self {
            core: value.core,
            winding: value.winding,
            surface_magnet_assembly: value.surface_magnet_assembly,
            sleeve: value.sleeve,
            config: value.config,
        }
    }
}

impl TryFrom<LinAssemblyBuilder> for LinAssembly {
    type Error = Error;

    fn try_from(value: LinAssemblyBuilder) -> Result<Self, Self::Error> {
        LinAssembly::with_config(
            value.core,
            value.winding,
            value.surface_magnet_assembly,
            value.sleeve,
            value.config,
        )
    }
}
