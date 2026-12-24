//! This module provides [`AssemblyExt`], which defines the common interface for
//! all assemblies. See [crate::assembly] for details.

use std::num::NonZeroU16;

use compare_variables::Comparison;
use stem_core::planar_geo::prelude::*;
use stem_winding::prelude::*;

use crate::assembly::{AssemblyComponents, AssemblyConfig, LinAssembly, RotAssembly, Sleeve};

#[cfg(feature = "cairo")]
use super::AssemblyDrawables;

#[cfg(feature = "serde")]
use serde::Serialize;

#[cfg(feature = "serde")]
use deserialize_untagged_verbose_error::DeserializeUntaggedVerboseError;

/**
A sealed trait providing a common interface for the [`RotAssembly`] and
[`LinAssembly`] types as well as the [`Assembly`], [`AssemblyRef`] and
[`AssemblyRefMut`] enums. It enables polymorphic access to shared assembly
functionality while restricting implementations to the intended assembly
types.

Many methods provided by this trait delegate to methods of [`CoreExt`] and
[`Winding`], providing a convenient assembly-level interface that handles
the absence of optional components. For example,
[`AssemblyExt::resistance`] calls [`Winding::resistance`] if the assembly
contains a [`winding`](AssemblyExt::winding), passing [`AssemblyExt::core`]
as the second argument. If no winding is present, it returns 0 Ω instead.
Another example would be [`AssemblyExt::surface_magnets`], which delegates to
[`CoreExt::surface_magnets`] and passes [`AssemblyExt::surface_magnet_assembly`]
as the second argument, returning an empty iterator if no surface magnet
assembly exists. The wrapped [`CoreExt`] and [`Winding`] methods hold the full
documentation and are linked within the wrapper docstring.

# Bounding box

Every implementor of this trait also implements [`ToBoundingBox`]. The
[`bounding_box`](ToBoundingBox::bounding_box) encompasses the entire assembly,
including the core, winding, surface magnets, interior magnets, and sleeve (if
present). It is equivalent to calling [`AssemblyExt::components`] and then
computing the bounding box of the resulting [`AssemblyComponents`], but computes
in O(1) time and space. It also takes the [`AssemblyExt::is_stator`] property
into account, which affects the position of the assembly components in the
common stator–rotor coordinate system. See [`AssemblyExt::is_stator`] for an
example.

# Air gap width

Some methods require access to the magnetic
[`effective_air_gap`](AssemblyExt::effective_air_gap) or
[`core_air_gap`](AssemblyExt::core_air_gap). These values are therefore stored
as part of the assembly, and owning or mutable assembly types provide
setter methods to configure them (see, for example,
[`Assembly::set_effective_air_gap`]).

When working with a stand-alone assembly, these values default to infinity,
representing an assembly without a counterpart. Users can explicitly set
them to finite values to account for the presence of a second assembly.
For example, [`AssemblyExt::carter_factor`] falls back to
[`CoreExt::carter_factor`], which requires the
[`core_air_gap`](AssemblyExt::core_air_gap).

When two assemblies are combined to form the stator and rotor of an
electrical [machine](crate::machine), the air gaps are calculated and set
automatically during construction.

See the [module-level documentation](crate::assembly) for an overview.
*/
pub trait AssemblyExt: crate::private::Sealed + planar_geo::prelude::ToBoundingBox {
    /// A reference to the magnetic core type associated with this assembly.
    /// This is a [`RotCore`] for [`RotAssembly`] and a [`LinCore`] for
    /// [`LinAssembly`]. The assembly enums use [`CoreRef`], a borrowing
    /// enum over both core types.
    type Core<'a>: CoreExt
    where
        Self: 'a;

    /// Returns a reference to the magnetic core of this assembly.
    ///
    /// The concrete core type depends on the assembly type. See
    /// [`AssemblyExt::Core`].
    fn core<'a>(&'a self) -> Self::Core<'a>;

    /// Returns a [`CoreRef`] borrowing the magnetic core of this assembly.
    ///
    /// This method is primarily intended for use in default implementations
    /// within this trait. In most cases, prefer [`AssemblyExt::core`], which
    /// returns the concrete core type associated with the assembly.
    fn core_ref<'b>(&'b self) -> CoreRef<'b>;

    /// Returns a reference to the assembly's [`Winding`], if present.
    fn winding(&self) -> Option<&dyn Winding>;

    /// Returns a slice over all interior magnet assemblies.
    ///
    /// This is a convenience wrapper around
    /// [`CoreExt::interior_magnet_assemblies`].
    fn interior_magnet_assemblies(&self) -> &[MagnetAssembly];

    /// Returns a reference to the assembly's surface [`MagnetAssembly`], if
    /// present.
    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly>;

    /// Returns a reference to the assembly's air gap [`Sleeve`], if present.
    fn sleeve<'a>(&'a self) -> Option<Sleeve<'a>>;

    /// Returns the [`AssemblyConfig`] used when creating this assembly.
    ///
    /// See [`AssemblyConfig`] for details.
    fn config(&self) -> &AssemblyConfig;

    /// Returns the d-axis pole coverage of `self` as a relative fraction of the
    /// entire air gap surface (value between 0 and 1). 0 means that the entire
    /// air gap surface is covered by the q-axis, 1 means that it is completely
    /// covered by the d-axis.
    ///
    /// This delegates to [`CoreExt::pole_coverage`] using the
    /// assembly's [`core`](AssemblyExt::core) and
    /// [`surface_magnet_assembly`](AssemblyExt::surface_magnet_assembly).
    fn pole_coverage(&self) -> f64;

    /// Returns the mass of the [`core`](AssemblyExt::core).
    ///
    /// This value is calculated and cached at construction time and therefore
    /// should be preferred over `self.core().mass()`.
    fn core_mass(&self) -> &VarQuantity<Mass>;

    /// Returns the mass of the [`sleeve`](AssemblyExt::sleeve).
    ///
    /// This value is calculated and cached at construction time and therefore
    /// should be preferred over `self.core().sleeve()`.
    fn sleeve_mass(&self) -> &VarQuantity<Mass>;

    /// Returns the mass of the [`winding`](AssemblyExt::winding).
    ///
    /// This value is calculated and cached at construction time and therefore
    /// should be preferred over deriving the winding mass manually. If no
    /// winding is present, this method returns 0 kg.
    fn winding_mass(&self) -> &VarQuantity<Mass>;

    /// Returns the mass of the
    /// [`surface_magnet_assembly`](AssemblyExt::surface_magnet_assembly).
    ///
    /// This value is calculated and cached at construction time and therefore
    /// should be preferred over deriving the magnet mass manually. If no
    /// surface magnet assembly is present, this method returns 0 kg.
    fn surface_magnets_mass(&self) -> &VarQuantity<Mass>;

    /// Returns the mass of all interior magnet assemblies within the
    /// [`core`](AssemblyExt::core).
    ///
    /// This value is calculated and cached at construction time and therefore
    /// should be preferred over deriving the magnet mass manually. If no
    /// interior magnet assembly is present, this method returns 0 kg.
    fn interior_magnets_mass(&self) -> &VarQuantity<Mass>;

    /// Checks whether the [`winding`](AssemblyExt::winding) exhibits phase
    /// symmetry.
    ///
    /// If no winding is present, this method returns true. Otherwise, it uses
    /// [`Winding::is_symmetric_in_core`] together with the assembly's
    /// [`core`](AssemblyExt::core) to determine this value. This value is
    /// calculated and cached at construction time and should therefore be
    /// preferred over manual calculation.
    fn is_symmetric(&self) -> bool;

    /// Returns the number of pole pairs of the assembly.
    ///
    /// This method delegates to [`CoreExt::pole_pairs`]. If a winding is
    /// present, its number of pole pairs ([`Winding::pole_pairs`]) must match
    /// this value; otherwise, building the assembly fails.
    fn pole_pairs(&self) -> NonZeroU16;

    /// Returns the number of slots of the assembly.
    ///
    /// This method delegates to [`CoreExt::slots`]. If a winding is present,
    /// its number of slots ([`Winding::slots`]) must match this value;
    /// otherwise, building the assembly fails.
    fn slots(&self) -> u16;

    /// Returns the number of phases of the winding, or 0 if no winding is
    /// present. Returning 0 in the latter case allows callers to use this
    /// method directly in numerical calculations without handling an
    /// optional value.
    fn phases(&self) -> u16;

    /// Returns the total number of surface magnets.
    ///
    /// If a surface magnet assembly is present, this value is
    /// [`MagnetAssembly::num_magnets`] times the number of
    /// [`poles`](AssemblyExt::poles).
    fn num_surface_magnets(&self) -> usize;

    /// Returns the flux linkage per air-gap flux density for the given phase
    /// and spatial order.
    ///
    /// This delegates to [`Winding::flux_linkage_per_air_gap_flux_density`]
    /// using the assembly's [`winding`](AssemblyExt::winding),
    /// [`core`](AssemblyExt::core) and the stored
    /// [`effective_air_gap`](AssemblyExt::effective_air_gap). If the assembly
    /// has no winding, this function returns 0 m².
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `phase` and `spatial_order` combination. If so, it
    /// returns that value; otherwise, it calculates the value and stores
    /// it in the cache. See the [module-level documentation](crate::assembly)
    /// for details.
    fn flux_linkage_per_air_gap_flux_density(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> Area;

    /// Returns the conversion factor that relates RMS phase current to the
    /// electric loading of the machine.
    ///
    /// This delegates to
    /// [`stem_winding::winding::current_to_electric_loading_conversion_factor`]
    /// using the properties of [`winding`](AssemblyExt::winding) and
    /// [`core`](AssemblyExt::core). If the assembly has no winding, this
    /// function returns 0 1/m.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `phase`. If so, it returns that value; otherwise,
    /// it calculates the value and stores it in the cache. See the
    /// [module-level documentation](crate::assembly) for details.
    fn current_to_electric_loading_conversion_factor(&self, phase: NonZeroU16) -> ReciprocalLength;

    /// Returns the slot opening factor for the given `spatial_order`.
    ///
    /// This method delegates to [`CoreExt::slot_opening_factor`]. If caching is
    /// enabled, this method first checks whether a cached value exists for
    /// the given `spatial_order`. If so, it returns that value; otherwise, it
    /// calculates the value and stores it in the cache. See the
    /// [module-level documentation](crate::assembly) for details.
    fn slot_opening_factor(&self, spatial_order: SpatialOrder) -> f64;

    /// Returns the effective winding factor for the given phase and spatial
    /// order.
    ///
    /// This delegates to [`Winding::effective_winding_factor`] using the
    /// assembly's [`winding`](AssemblyExt::winding) and
    /// [`core`](AssemblyExt::core). If the assembly has no winding, this
    /// function returns 0.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `phase` and `spatial_order` combination. If so, it
    /// returns that value; otherwise, it calculates the value and stores
    /// it in the cache. See the [module-level documentation](crate::assembly)
    /// for details.
    fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64;

    /// Returns the length of one half turn of the end winding associated with
    /// the specified [`Zone`].
    ///
    /// This delegates to [`Winding::end_winding_half_turn_length`] using the
    /// assembly's [`winding`](AssemblyExt::winding) and
    /// [`core`](AssemblyExt::core). If the given zone is not part of the
    /// winding or if the assembly has no winding, this method returns 0 m.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `zone`. If so, it returns that value; otherwise,
    /// it calculates the value and stores it in the cache. See the
    /// [module-level documentation](crate::assembly) for details.
    fn end_winding_half_turn_length(&self, zone: Zone) -> Length;

    /// Returns the winding resistance for the given phase.
    ///
    /// This delegates to [`Winding::resistance`] using the assembly's
    /// [`winding`](AssemblyExt::winding) and [`core`](AssemblyExt::core). If
    /// the assembly has no winding, this function returns 0 Ω.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `phase`. If so, it returns that value; otherwise,
    /// it calculates the value and stores it in the cache. See the
    /// [module-level documentation](crate::assembly) for details.
    fn resistance(&self, phase: NonZeroU16) -> VarQuantity<ElectricalResistance>;

    /// Returns the main winding inductance for the given phase and spatial
    /// order.
    ///
    /// This delegates to [`Winding::main_inductance`] using the assembly's
    /// [`winding`](AssemblyExt::winding), [`core`](AssemblyExt::core) and
    /// [`effective_air_gap`](AssemblyExt::effective_air_gap). If
    /// the assembly has no winding, this function returns 0 H.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `phase` and `spatial_order` combination. If so, it
    /// returns that value; otherwise, it calculates the value and stores
    /// it in the cache. See the [module-level documentation](crate::assembly)
    /// for details.
    fn main_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance>;

    /// Returns the air gap leakage winding inductance for the given phase and
    /// spatial order.
    ///
    /// This delegates to [`Winding::main_inductance`] using the assembly's
    /// [`winding`](AssemblyExt::winding), [`core`](AssemblyExt::core) and
    /// [`effective_air_gap`](AssemblyExt::effective_air_gap). If
    /// the assembly has no winding, this function returns 0 H.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `phase`. If so, it returns that value; otherwise,
    /// it calculates the value and stores it in the cache. See the
    /// [module-level documentation](crate::assembly) for details.
    fn air_gap_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance>;

    /// Returns the end winding leakage inductance for the given phase and
    /// spatial order.
    ///
    /// This delegates to [`Winding::main_inductance`] using the assembly's
    /// [`winding`](AssemblyExt::winding), [`core`](AssemblyExt::core) and
    /// [`effective_air_gap`](AssemblyExt::effective_air_gap). If
    /// the assembly has no winding, this function returns 0 H.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `phase`. If so, it returns that value; otherwise,
    /// it calculates the value and stores it in the cache. See the
    /// [module-level documentation](crate::assembly) for details.
    fn end_winding_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance>;

    /// Returns the slot leakage inductance for the given phase and spatial
    /// order.
    ///
    /// This delegates to [`Winding::main_inductance`] using the assembly's
    /// [`winding`](AssemblyExt::winding), [`core`](AssemblyExt::core) and
    /// [`effective_air_gap`](AssemblyExt::effective_air_gap). If
    /// the assembly has no winding, this function returns 0 H.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `phase`. If so, it returns that value; otherwise,
    /// it calculates the value and stores it in the cache. See the
    /// [module-level documentation](crate::assembly) for details.
    fn slot_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance>;

    /// Converts the reference of `self` into a [`AssemblyRef`] enum.
    ///
    /// The [`AssemblyRef`] enum acts as a type-erased wrapper around the
    /// assembly, allowing for dynamic dispatch and polymorphism. This can be
    /// useful when using an assembly as an argument for a trait object method.
    fn as_assembly_ref(&self) -> AssemblyRef<'_>;

    /// Returns whether caching is enabled or not.
    ///
    /// This method is available if the `caching` feature is enabled. See the
    /// [trait-level documentation](AssemblyExt) for details.
    #[cfg(feature = "caching")]
    fn caching_enabled(&self) -> bool;

    // =========================================================================

    /// Returns the distance between the stator and rotor cores.
    ///
    /// Note that this distance can differ from the
    /// [`geometric_air_gap`](crate::machine::MachineExt::geometric_air_gap)
    /// between the assemblies if air-gap windings, surface magnets or sleeves
    /// are present. See the [`LinMachine`](crate::machine::LinMachine) and
    /// [`RotMachine`](crate::machine::RotMachine) documentation for
    /// illustrations of the differences.
    fn core_air_gap(&self) -> Length {
        self.config().core_air_gap
    }

    /// Returns the magnetically effective air gap between the stator and rotor
    /// cores.
    ///
    /// This value accounts for the Carter factors (`kc`) of both cores and is
    /// calculated as their product multiplied by the
    /// [`AssemblyExt::core_air_gap`]:
    ///
    /// `effective_air_gap = kc_stator * kc_rotor * core_air_gap`
    ///
    /// The Carter factor of the counterpart's core is also required for this
    /// calculation. Consequently, when evaluating a standalone assembly, this
    /// value cannot be determined independently and can instead be set
    /// directly, as discussed in the [trait documentation](AssemblyExt).
    fn effective_air_gap(&self) -> Length {
        self.config().effective_air_gap
    }

    /// Returns whether `self` represents the stator (non-moving part) of a
    /// [machine](crate::machine).
    ///
    /// This property is mainly used to determine the position and orientation
    /// of the [`AssemblyComponents`] and [`AssemblyDrawables`] returned by
    /// [`AssemblyExt::components`] and [`AssemblyExt::drawables`],
    /// respectively, in the common stator–rotor coordinate system. For a
    /// linear rotor assembly, the assembly is mirrored about the x-axis and
    /// shifted according
    /// to the [`core_air_gap`](AssemblyExt::core_air_gap). This is demonstrated
    /// in the example below and visualized in the documentation of
    /// [`AssemblyExt::drawables`].
    ///
    /// Owning or mutable assembly types provide setter methods to configure
    /// this property (see, for example, [`Assembly::set_is_stator`]). When two
    /// assemblies are combined to form the stator and rotor of an electrical
    /// [machine](crate::machine), this property is set automatically during
    /// construction.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::{num::NonZeroU16, sync::Arc};
    ///
    /// use approxim::assert_abs_diff_eq;
    /// use stem_machine::prelude::*;
    ///
    /// let core = LinCore::new(LinCoreBuilder {
    ///     axial_length: Length::new::<millimeter>(165.0),
    ///     axial_coil_overhang: Length::new::<millimeter>(0.0),
    ///     skew_angle: 0.0,
    ///     iron_fill_factor: 0.95,
    ///     material: Arc::new(Material::default()),
    ///     pole_pairs: NonZeroU16::new(5).expect("not zero"),
    ///     air_gap: Box::new(PlainAirGap::with_num_segments(0)),
    ///     flux_barrier: None,
    ///     height: Length::new::<millimeter>(10.0),
    ///     width: Length::new::<millimeter>(200.0),
    /// })
    /// .expect("valid core");
    ///
    /// let magnet = BlockMagnet::new(
    ///     Length::new::<millimeter>(20.0),
    ///     Length::new::<millimeter>(8.0),
    ///     Length::new::<millimeter>(5.0),
    ///     Length::new::<millimeter>(0.0),
    ///     Arc::new(Material::default()),
    /// )
    /// .expect("valid magnet");
    /// let surface_magnet_assembly = MagnetAssembly::new(
    ///     magnet,
    ///     1.try_into().expect("not zero"),
    ///     2.try_into().expect("not zero"),
    /// );
    ///
    /// let sleeve = SleeveParams::new(Arc::new(Material::default()), Length::new::<millimeter>(2.0)).expect("valid sleeve");
    ///
    /// let mut assembly = LinAssembly::new(core, None, Some(surface_magnet_assembly), Some(sleeve)).expect("valid assembly");
    ///
    /// // Use the assembly as a stator
    /// assembly.set_is_stator(true);
    /// assert!(assembly.is_stator());
    ///
    /// // Bounding box height = core height + magnet height + sleeve height
    /// let bb = assembly.bounding_box();
    /// assert_abs_diff_eq!(bb.xmin(), 0.0, epsilon = 1e-6);
    /// assert_abs_diff_eq!(bb.xmax(), 0.2, epsilon = 1e-6);
    /// assert_abs_diff_eq!(bb.ymin(), -0.007, epsilon = 1e-6);
    /// assert_abs_diff_eq!(bb.ymax(), 0.01, epsilon = 1e-6);
    ///
    /// // Use the assembly as a rotor. Note the mirroring of the bounding box along the x-axis.
    /// assembly.set_is_stator(false);
    /// assert!(!assembly.is_stator());
    ///
    /// let bb = assembly.bounding_box();
    /// assert_abs_diff_eq!(bb.xmin(), 0.0, epsilon = 1e-6);
    /// assert_abs_diff_eq!(bb.xmax(), 0.2, epsilon = 1e-6);
    /// assert_abs_diff_eq!(bb.ymin(), -0.01, epsilon = 1e-6);
    /// assert_abs_diff_eq!(bb.ymax(), 0.007, epsilon = 1e-6);
    ///
    /// // Set a finite core air gap. This shifts the rotor assembly downwards
    /// // in the stator–rotor coordinate system.
    /// assembly.set_core_air_gap(Length::new::<millimeter>(10.0));
    /// assert!(!assembly.is_stator());
    ///
    /// let bb = assembly.bounding_box();
    /// assert_abs_diff_eq!(bb.xmin(), 0.0, epsilon = 1e-6);
    /// assert_abs_diff_eq!(bb.xmax(), 0.2, epsilon = 1e-6);
    /// assert_abs_diff_eq!(bb.ymin(), -0.02, epsilon = 1e-6);
    /// assert_abs_diff_eq!(bb.ymax(), -0.003, epsilon = 1e-6);
    /// ```
    fn is_stator(&self) -> bool {
        self.config().is_stator
    }

    /// Returns the number of poles of the assembly.
    ///
    /// This is two times [`AssemblyExt::poles`].
    fn poles(&self) -> NonZeroU16 {
        NonZeroU16::new(2 * self.pole_pairs().get()).expect("2 times nonzero is nonzero")
    }

    /// Returns an iterator over the [`CoilProperties`], if the assembly holds
    /// a winding. Otherwise, returns `None` instead.
    ///
    /// This delegates to [`Winding::coil_properties_iter`] using the
    /// assembly's [`winding`](AssemblyExt::winding) and
    /// [`core`](AssemblyExt::core).
    fn coil_properties_iter<'a>(&'a self) -> Option<CoilPropertyIterator<'a>> {
        self.winding()
            .map(move |w| w.coil_properties_iter(self.core_ref()))
    }

    /// Returns a [`CoilProperties`] context for the [`Coil`] containing the
    /// specified [`Zone`]. If there is no coil at the specified zone (which is
    /// particularly true if the assembly has no winding), returns None instead.
    ///
    /// This delegates to [`Winding::coil_properties_at`] using the
    /// assembly's [`winding`](AssemblyExt::winding) and
    /// [`core`](AssemblyExt::core).
    fn coil_properties_at<'a>(&'a self, zone: Zone) -> Option<CoilProperties<'a>> {
        self.winding()
            .and_then(|w| w.coil_properties_at(self.core_ref(), zone))
    }

    /// Returns whether the assembly is linear or rotary.
    ///
    /// This property is determined by the [`core`](AssemblyExt::core) and
    /// therefore forwards directly to [`CoreExt::lin_or_rot`].
    fn lin_or_rot(&self) -> stem_core::LinOrRot {
        self.core().lin_or_rot()
    }

    /// Returns the total mass of the assembly.
    ///
    /// This is the sum of the [`core_mass`](AssemblyExt::core_mass),
    /// [`sleeve_mass`](AssemblyExt::sleeve_mass),
    /// [`winding_mass`](AssemblyExt::winding_mass),
    /// [`surface_magnets_mass`](AssemblyExt::surface_magnets_mass) and
    /// [`interior_magnets_mass`](AssemblyExt::interior_magnets_mass).
    fn mass(&self) -> VarQuantity<Mass> {
        self.core_mass().clone()
            + self.sleeve_mass()
            + self.winding_mass()
            + self.surface_magnets_mass()
            + self.interior_magnets_mass()
    }

    /// Returns an iterator over the surface magnet shapes.
    ///
    /// This delegates to [`CoreExt::surface_magnets`] using the
    /// assembly's
    /// [`surface_magnet_assembly`](AssemblyExt::surface_magnet_assembly) as the
    /// second argument. If no surface magnet assembly is present, the
    /// [`Magnets`] iterator is empty and yields no items.
    fn surface_magnets(&self, split: bool) -> Magnets {
        match self.surface_magnet_assembly() {
            Some(ma) => self.core().surface_magnets(ma, split),
            None => Magnets::from_iter([].into_iter()),
        }
    }

    /// Returns an iterator over the interior magnet shapes.
    ///
    /// This is a convenience wrapper around [`CoreExt::interior_magnets`].
    fn interior_magnets(&self, split: bool) -> Magnets {
        self.core().interior_magnets(split)
    }

    /// Returns the total volume of all wires of the [`AssemblyExt::winding`].
    ///
    /// If the assembly has no winding, this function returns 0 m³.
    fn wire_volume(&self) -> Volume {
        self.winding()
            .map(|w| {
                w.coil_properties_iter(self.core().as_core_ref())
                    .map(|cp| cp.volume())
                    .sum()
            })
            .unwrap_or_default()
    }

    /// Returns an iterator over the winding zone contours.
    ///
    /// This delegates to [`CoreExt::winding_zones`] and derives the
    /// [`CoilLayout`] from the [`winding`](AssemblyExt::winding) of the
    /// assembly. If no winding is present, it uses [`CoilLayout::Single`].
    fn winding_zones(&self) -> WindingZones {
        let coil_layout = self
            .winding()
            .map(|w| w.coil_layout())
            .unwrap_or(CoilLayout::Single);
        self.core().winding_zones(&coil_layout)
    }

    /// Returns an iterator over the winding zone drawables.
    ///
    /// If a winding is present, this method returns the iterator produced by
    /// [`Winding::zone_drawables`] for the given `zone_config`. Otherwise, it
    /// returns `None`.
    #[cfg(feature = "cairo")]
    fn winding_zone_drawables<'a>(
        &'a self,
        zone_config: &'a ZoneDrawablesConfig,
    ) -> Option<stem_winding::draw::WindingZoneDrawables<'a>> {
        self.winding()
            .map(|wdg| wdg.zone_drawables(self.core().as_core_ref(), zone_config))
    }

    /// Returns the [`Shape`] of the sleeve, if one is present.
    fn sleeve_shape(&self) -> Option<Shape> {
        self.sleeve().map(|sleeve| sleeve.shape())
    }

    /// Returns the [`Drawable`] of the sleeve, if one is present.
    ///
    /// This is the [`sleeve_shape`](AssemblyExt::sleeve_shape) combined with a
    /// default sleeve color. See [`AssemblyExt::drawables`] for an example
    /// image of a machine with a stator and a rotor sleeve.
    #[cfg(feature = "cairo")]
    fn sleeve_drawable(&self) -> Option<Drawable> {
        self.sleeve().map(|sleeve| sleeve.drawable())
    }

    /// Returns an iterator over all components of the assembly.
    ///
    /// The [`AssemblyComponents`] iterator yields the [`Shape`] or [`Contour`]
    /// of each component (core, winding, surface magnets, interior magnets and
    /// sleeve) wrapped in an [`AssemblyComponent`](super::AssemblyComponent)
    /// enum. If a component is not present, the iterator does not yield the
    /// corresponding [`AssemblyComponent`](super::AssemblyComponent) variant.
    ///
    /// The [`AssemblyComponent`](super::AssemblyComponent) variants for winding
    /// and magnets contain additional metadata such as the winding [`Zone`] or
    /// pole of the yielded geometric entity.
    ///
    /// The geometric entities are positioned in the common stator-rotor
    /// coordinate system of [`LinAssembly`] or [`RotAssembly`] respectively.
    /// See their documentation for details. The role of `self` is determined
    /// by [`AssemblyExt::is_stator`]. The [`AssemblyExt::drawables`]
    /// documentation visualizes this behaviour.
    ///
    /// If one is just interested in the extents of the assembly, use
    /// [`ToBoundingBox::bounding_box`] instead, which computes the bounding box
    /// of the assembly in O(1) time and space.
    ///
    /// # Examples
    ///
    /// A linear assembly with surface magnets and a sleeve. This is the rotor
    /// from the [`AssemblyExt::drawables`] documentation.
    ///
    /// ```
    /// use std::{num::NonZeroU16, sync::Arc, assert_matches};
    ///
    /// use approxim::assert_abs_diff_eq;
    /// use stem_machine::prelude::*;
    ///
    /// let core = LinCore::new(LinCoreBuilder {
    ///     axial_length: Length::new::<millimeter>(165.0),
    ///     axial_coil_overhang: Length::new::<millimeter>(0.0),
    ///     skew_angle: 0.0,
    ///     iron_fill_factor: 0.95,
    ///     material: Arc::new(Material::default()),
    ///     pole_pairs: NonZeroU16::new(5).expect("not zero"),
    ///     air_gap: Box::new(PlainAirGap::with_num_segments(0)),
    ///     flux_barrier: None,
    ///     height: Length::new::<millimeter>(10.0),
    ///     width: Length::new::<millimeter>(200.0),
    /// })
    /// .expect("valid core");
    ///
    /// let magnet = BlockMagnet::new(
    ///     Length::new::<millimeter>(20.0),
    ///     Length::new::<millimeter>(8.0),
    ///     Length::new::<millimeter>(5.0),
    ///     Length::new::<millimeter>(0.0),
    ///     Arc::new(Material::default()),
    /// )
    /// .expect("valid magnet");
    /// let surface_magnet_assembly = MagnetAssembly::new(
    ///     magnet,
    ///     1.try_into().expect("not zero"),
    ///     2.try_into().expect("not zero"),
    /// );
    ///
    /// let sleeve = SleeveParams::new(Arc::new(Material::default()), Length::new::<millimeter>(2.0)).expect("valid sleeve");
    ///
    /// let assembly = LinAssembly::new(core, None, Some(surface_magnet_assembly), Some(sleeve)).expect("valid assembly");
    ///
    /// let mut components = assembly.components();
    ///
    /// // Iterator first yields the core shape
    /// assert_matches!(components.next(), Some(AssemblyComponent::Core(_)));
    ///
    /// // The next component is the sleeve
    /// assert_matches!(components.next(), Some(AssemblyComponent::Sleeve(_)));
    ///
    /// // Assembly has 10 poles and 2 magnets per pole, so the next 20 components are surface magnets.
    /// for n in 0..20 {
    ///     let pole = n / 2;
    ///     if let AssemblyComponent::SurfaceMagnet(sm) = components.next().expect("has item") {
    ///         assert_eq!(sm.pole, pole);
    ///     } else {
    ///         unreachable!("expected surface magnet as the {}th component", n);
    ///     }
    /// }
    ///
    /// // Iterator is exhausted
    /// assert_matches!(components.next(), None);
    /// ```
    fn components(&self) -> AssemblyComponents {
        let core_air_gap = self.core_air_gap();
        let linear_core_air_gap = if !self.is_stator()
            && self.lin_or_rot() == stem_core::LinOrRot::Lin
            && core_air_gap.is_finite()
        {
            Some(core_air_gap)
        } else {
            None
        };

        AssemblyComponents {
            core: Some(self.core().shape().clone()),
            sleeve: self.sleeve_shape(),
            surface_magnets: self.surface_magnets(false),
            interior_magnets: self.interior_magnets(false),
            winding_zones: self.winding_zones(),
            linear_core_air_gap,
        }
    }

    /// Returns an iterator over all drawable components of the assembly.
    ///
    /// The [`AssemblyDrawables`] iterator yields the [`Drawable`] of each
    /// component (core, winding, surface magnets, interior magnets and
    /// sleeve) wrapped in an [`AssemblyDrawable`](super::AssemblyDrawable)
    /// enum. If a component is not present, the iterator does not yield the
    /// corresponding [`AssemblyDrawable`](super::AssemblyDrawable) variant.
    ///
    /// The [`AssemblyDrawable`](super::AssemblyDrawable) variants for winding
    /// and magnets contain additional metadata such as the winding [`Zone`] or
    /// pole of the yielded drawable.
    ///
    /// The drawables are positioned in the common stator-rotor
    /// coordinate system of [`LinAssembly`] or [`RotAssembly`] respectively.
    /// See their documentation for details. The role of `self` is determined
    /// by [`AssemblyExt::is_stator`]. This behaviour is visualized in the
    /// example image below.
    ///
    /// # Examples
    ///
    /// The following code shows how to define a linear surface-magnet machine
    /// with a tooth coil winding and sleeves around rotor and stator. After the
    /// machine has been created, it is plotted using the
    /// [cairo_viewport](https://crates.io/crates/cairo_viewport) crate.
    #[doc = ""]
    #[cfg_attr(
        feature = "doc-images",
        doc = "![Example of a linear machine with surface magnets and sleeves on rotor and stator][linear_machine]"
    )]
    #[cfg_attr(
        not(feature = "doc-images"),
        doc = "**Doc images not enabled**. Compile docs with
        `cargo doc --features 'doc-images'` and Rust version >= 1.54."
    )]
    #[cfg_attr(
        feature = "doc-images",
        embed_doc_image::embed_doc_image("linear_machine", "docs/img/lin_machine.svg")
    )]
    ///
    /// ```no_run
    /// use std::{num::NonZeroU16, sync::Arc};
    ///
    /// use cairo_viewport::*;
    /// use stem_machine::prelude::*;
    ///
    /// // 12-slot-10-pole double-layer winding
    /// let winding = ToothCoilWinding::new(ToothCoilMinimalBuilder {
    ///     slots: NonZeroU16::new(12).expect("not zero"),
    ///     pole_pairs: NonZeroU16::new(5).expect("not zero"),
    ///     phases: NonZeroU16::new(3).expect("not zero"),
    ///     layers: NonZeroU16::new(2).expect("not zero"),
    ///     winding_table_constructor: WindingTableConstructor::Tingley,
    /// }).expect("valid winding");
    ///
    /// // Rectangular slot
    /// let slot = RectangularSlot::new(
    ///     Length::new::<millimeter>(10.0),
    ///     Length::new::<millimeter>(2.0),
    ///     Length::new::<millimeter>(12.0),
    ///     Length::new::<millimeter>(1.0),
    ///     true,
    /// ).expect("valid slot");
    ///
    /// // Slotted stator core
    /// let core = LinCore::new(LinCoreBuilder {
    ///     axial_length: Length::new::<millimeter>(165.0),
    ///     axial_coil_overhang: Length::new::<millimeter>(6.0),
    ///     skew_angle: 0.0,
    ///     iron_fill_factor: 0.95,
    ///     material: Arc::new(Material::default()),
    ///     pole_pairs: NonZeroU16::new(5).expect("not zero"),
    ///     air_gap: Box::new(SlottedAirGap::new(
    ///         NonZeroU16::new(12).expect("not zero"),
    ///         true,
    ///         CarterFactorModel::Bin12,
    ///         Arc::new(slot),
    ///     )),
    ///     flux_barrier: None,
    ///     height: Length::new::<millimeter>(20.0),
    ///     width: Length::new::<millimeter>(200.0),
    /// }).expect("valid core");
    ///
    /// // Stator sleeve
    /// let sleeve = SleeveParams::new(
    ///     Arc::new(Material::default()),
    ///     Length::new::<millimeter>(2.0),
    /// ).expect("valid sleeve");
    ///
    /// // Linear assembly of the stator
    /// let stator = LinAssembly::new(core, Some(Arc::new(winding)), None, Some(sleeve)).expect("valid assembly");
    ///
    /// // Rotor core
    /// let core = LinCore::new(LinCoreBuilder {
    ///     axial_length: Length::new::<millimeter>(165.0),
    ///     axial_coil_overhang: Length::new::<millimeter>(0.0),
    ///     skew_angle: 0.0,
    ///     iron_fill_factor: 0.95,
    ///     material: Arc::new(Material::default()),
    ///     pole_pairs: NonZeroU16::new(5).expect("not zero"),
    ///     air_gap: Box::new(PlainAirGap::with_num_segments(0)),
    ///     flux_barrier: None,
    ///     height: Length::new::<millimeter>(10.0),
    ///     width: Length::new::<millimeter>(200.0),
    /// }).expect("valid core");
    ///
    /// // Magnet for the magnet assembly
    /// let magnet = BlockMagnet::new(
    ///     Length::new::<millimeter>(20.0),
    ///     Length::new::<millimeter>(8.0),
    ///     Length::new::<millimeter>(5.0),
    ///     Length::new::<millimeter>(0.0),
    ///     Arc::new(Material::default()),
    /// ).expect("valid magnet");
    ///
    /// // Magnet assembly with two tangential magnets per pole
    /// let surface_magnet_assembly = MagnetAssembly::new(
    ///     magnet,
    ///     1.try_into().expect("not zero"),
    ///     2.try_into().expect("not zero"),
    /// );
    ///
    /// // Rotor sleeve
    /// let sleeve = SleeveParams::new(
    ///     Arc::new(Material::default()),
    ///     Length::new::<millimeter>(2.0),
    /// ).expect("valid sleeve");
    ///
    /// // Linear assembly of the rotor
    /// let rotor = LinAssembly::new(core, None, Some(surface_magnet_assembly), Some(sleeve)).expect("valid assembly");
    ///
    /// // A fully-defined linear machine
    /// let machine = LinMachine::new(
    ///     "Linear machine".into(),
    ///     stator,
    ///     rotor,
    ///     Length::new::<millimeter>(2.0),
    /// ).expect("valid machine");
    ///
    /// // Setup for drawing the image
    /// let zone_config = ZoneDrawablesConfig::new(
    ///     ZoneBackgroundColor::Phase,
    ///     ZoneCenterConfig::Arrow(ZoneArrowConfig::new(false, 0.8, None)),
    ///     true,
    /// );
    /// let view = Viewport::from_bounding_box(&machine.bounding_box(), SideLength::Long(800));
    /// view.write_to_file("lin_machine.svg", |cr| {
    ///     cr.set_source_rgb(1.0, 1.0, 1.0);
    ///     cr.paint()?;
    ///
    ///     // Iterate over all stator drawables
    ///     for d in machine.stator().drawables(&zone_config, true) {
    ///         d.draw(cr)?;
    ///     }
    ///
    ///     // Iterate over all rotor drawables. Note that no coordinate system
    ///     // shift is necessary, because the drawables are already positioned
    ///     // in the common coordinate system.
    ///     for d in machine.rotor().drawables(&zone_config, true) {
    ///         d.draw(cr)?;
    ///     }
    ///
    ///     return Ok(());
    /// }).expect("succeeded");
    /// ```
    #[cfg(feature = "cairo")]
    fn drawables<'a>(
        &'a self,
        zone_config: &'a ZoneDrawablesConfig,
        split: bool,
    ) -> AssemblyDrawables<'a> {
        let core_air_gap = self.core_air_gap();
        let linear_core_air_gap = if !self.is_stator()
            && self.lin_or_rot() == stem_core::LinOrRot::Lin
            && core_air_gap.is_finite()
        {
            Some(core_air_gap)
        } else {
            None
        };

        AssemblyDrawables {
            core: Some(self.core().drawable().into()),
            sleeve: self.sleeve_drawable(),
            surface_magnets: self.surface_magnets(split),
            interior_magnets: self.interior_magnets(split),
            winding_zones: self.winding_zone_drawables(zone_config),
            linear_core_air_gap,
        }
    }

    /// Returns the ratio between the [`winding_area`](Slot::winding_area) of
    /// the `slot` and the conductor cross section of all wires within it.
    ///
    /// This method returns 0 if the assembly has no
    /// [`winding`](AssemblyExt::winding) or if the slot is equal to or larger
    /// than [`Winding::slots`]. Otherwise, it calculates the slot fill factor
    /// for all wires within the slot using
    /// [`Wire::slot_fill_factor_conductor`].
    ///
    /// # Examples
    ///
    /// ```
    /// use std::{num::NonZeroU16, sync::Arc};
    ///
    /// use stem_machine::prelude::*;
    ///
    /// // 12-slot-10-pole double-layer winding
    /// let mut winding = ToothCoilWinding::new(ToothCoilMinimalBuilder {
    ///     slots: NonZeroU16::new(12).expect("not zero"),
    ///     pole_pairs: NonZeroU16::new(5).expect("not zero"),
    ///     phases: NonZeroU16::new(3).expect("not zero"),
    ///     layers: NonZeroU16::new(2).expect("not zero"),
    ///     winding_table_constructor: WindingTableConstructor::Tingley,
    /// }).expect("valid winding");
    ///
    /// winding.set_turns_per_coil(100.try_into().expect("not zero"));
    ///
    /// let wire = SffWire::new(Arc::new(Default::default()), 0.4, 0.5).expect("valid wire");
    /// winding.set_wire(Arc::new(wire));
    ///
    /// // Rectangular slot
    /// let slot = RectangularSlot::new(
    ///     Length::new::<millimeter>(10.0),
    ///     Length::new::<millimeter>(2.0),
    ///     Length::new::<millimeter>(12.0),
    ///     Length::new::<millimeter>(1.0),
    ///     true,
    /// ).expect("valid slot");
    ///
    /// // Slotted core
    /// let core = LinCore::new(LinCoreBuilder {
    ///     axial_length: Length::new::<millimeter>(165.0),
    ///     axial_coil_overhang: Length::new::<millimeter>(6.0),
    ///     skew_angle: 0.0,
    ///     iron_fill_factor: 0.95,
    ///     material: Arc::new(Material::default()),
    ///     pole_pairs: NonZeroU16::new(5).expect("not zero"),
    ///     air_gap: Box::new(SlottedAirGap::new(
    ///         NonZeroU16::new(12).expect("not zero"),
    ///         true,
    ///         CarterFactorModel::Bin12,
    ///         Arc::new(slot),
    ///     )),
    ///     flux_barrier: None,
    ///     height: Length::new::<millimeter>(20.0),
    ///     width: Length::new::<millimeter>(200.0),
    /// }).expect("valid core");
    ///
    /// // Linear assembly
    /// let assembly = LinAssembly::new(core, Some(Arc::new(winding)), None, None).expect("valid assembly");
    ///
    /// assert_eq!(assembly.slot_fill_factor_conductor_at(0), 0.4);
    /// assert_eq!(assembly.slot_fill_factor_conductor_at(10), 0.4);
    ///
    /// // Winding only has 2 slots.
    /// assert_eq!(assembly.slot_fill_factor_conductor_at(15), 0.0);
    /// ```
    fn slot_fill_factor_conductor_at(&self, slot: u16) -> f64 {
        slot_fill_factor_at(self, slot, Wire::slot_fill_factor_conductor).unwrap_or_default()
    }

    /// Returns the ratio between the [`winding_area`](Slot::winding_area) of
    /// the `slot` and the overall cross section of all wires within it.
    ///
    /// This method returns 0 if the assembly has no
    /// [`winding`](AssemblyExt::winding) or if the slot is equal to or larger
    /// than [`Winding::slots`]. Otherwise, it calculates the slot fill factor
    /// for all wires within the slot using [`Wire::slot_fill_factor_overall`].
    ///
    /// # Examples
    ///
    /// ```
    /// use std::{num::NonZeroU16, sync::Arc};
    ///
    /// use stem_machine::prelude::*;
    ///
    /// // 12-slot-10-pole double-layer winding
    /// let mut winding = ToothCoilWinding::new(ToothCoilMinimalBuilder {
    ///     slots: NonZeroU16::new(12).expect("not zero"),
    ///     pole_pairs: NonZeroU16::new(5).expect("not zero"),
    ///     phases: NonZeroU16::new(3).expect("not zero"),
    ///     layers: NonZeroU16::new(2).expect("not zero"),
    ///     winding_table_constructor: WindingTableConstructor::Tingley,
    /// }).expect("valid winding");
    ///
    /// winding.set_turns_per_coil(100.try_into().expect("not zero"));
    ///
    /// let wire = SffWire::new(Arc::new(Default::default()), 0.4, 0.5).expect("valid wire");
    /// winding.set_wire(Arc::new(wire));
    ///
    /// // Rectangular slot
    /// let slot = RectangularSlot::new(
    ///     Length::new::<millimeter>(10.0),
    ///     Length::new::<millimeter>(2.0),
    ///     Length::new::<millimeter>(12.0),
    ///     Length::new::<millimeter>(1.0),
    ///     true,
    /// ).expect("valid slot");
    ///
    /// // Slotted core
    /// let core = LinCore::new(LinCoreBuilder {
    ///     axial_length: Length::new::<millimeter>(165.0),
    ///     axial_coil_overhang: Length::new::<millimeter>(6.0),
    ///     skew_angle: 0.0,
    ///     iron_fill_factor: 0.95,
    ///     material: Arc::new(Material::default()),
    ///     pole_pairs: NonZeroU16::new(5).expect("not zero"),
    ///     air_gap: Box::new(SlottedAirGap::new(
    ///         NonZeroU16::new(12).expect("not zero"),
    ///         true,
    ///         CarterFactorModel::Bin12,
    ///         Arc::new(slot),
    ///     )),
    ///     flux_barrier: None,
    ///     height: Length::new::<millimeter>(20.0),
    ///     width: Length::new::<millimeter>(200.0),
    /// }).expect("valid core");
    ///
    /// // Linear assembly
    /// let assembly = LinAssembly::new(core, Some(Arc::new(winding)), None, None).expect("valid assembly");
    ///
    /// assert_eq!(assembly.slot_fill_factor_overall_at(0), 0.5);
    /// assert_eq!(assembly.slot_fill_factor_overall_at(10), 0.5);
    ///
    /// // Winding only has 2 slots.
    /// assert_eq!(assembly.slot_fill_factor_overall_at(15), 0.0);
    /// ```
    fn slot_fill_factor_overall_at(&self, slot: u16) -> f64 {
        slot_fill_factor_at(self, slot, Wire::slot_fill_factor_overall).unwrap_or_default()
    }

    /// Returns the carter factor of the assembly.
    ///
    /// This delegates to [`CoreExt::carter_factor`] using
    /// [`AssemblyExt::core_air_gap`] as the second argument. The carter factor
    /// is used to calculate the
    /// [`effective_air_gap`](AssemblyExt::effective_air_gap) when two
    /// assemblies are combined into a [machine](crate::machine).
    fn carter_factor(&self) -> f64 {
        return self.core().carter_factor(self.core_air_gap());
    }

    /// Returns the air gap inductance of the assembly.
    ///
    /// This is the sum of [`AssemblyExt::main_inductance`] and
    /// [`AssemblyExt::air_gap_leakage_inductance`].
    fn air_gap_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        self.main_inductance(phase, SpatialOrder::Electrical(1))
            + self.air_gap_leakage_inductance(phase)
    }

    /// Returns the total leakage inductance of the assembly.
    ///
    /// This is the sum of [`AssemblyExt::air_gap_leakage_inductance`],
    /// [`AssemblyExt::slot_leakage_inductance`] and
    /// [`AssemblyExt::end_winding_leakage_inductance`].
    fn leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        self.air_gap_leakage_inductance(phase)
            + self.slot_leakage_inductance(phase)
            + self.end_winding_leakage_inductance(phase)
    }

    /// Returns the total inductance of the assembly.
    ///
    /// This is the sum of [`AssemblyExt::air_gap_inductance`],
    /// [`AssemblyExt::slot_leakage_inductance`] and
    /// [`AssemblyExt::end_winding_leakage_inductance`].
    fn inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        self.air_gap_inductance(phase)
            + self.slot_leakage_inductance(phase)
            + self.end_winding_leakage_inductance(phase)
    }
}

/// An owning enum wrapping a [`LinAssembly`] or [`RotAssembly`].
///
/// With `serde`, the representation is that of the contained assembly,
/// without an additional `Lin` or `Rot` tag.
///
/// This enum is intended for cases where an assembly is needed but its type
/// (linear or rotary) is unknown until runtime. This enum provides a
/// type-erased wrapper that behaves like an assembly by implementing
/// [`AssemblyExt`]. Every method implementation looks like this:
///
/// ```ignore
/// fn pole_pairs(&self) -> NonZeroU16 {
///     match self {
///         Self::Rot(rot_assembly) => rot_assembly.pole_pairs(),
///         Self::Lin(lin_assembly) => lin_assembly.pole_pairs(),
///     }
/// }
/// ```
#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, DeserializeUntaggedVerboseError))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum Assembly {
    /// A wrapped [`LinAssembly`].
    Lin(LinAssembly),
    /// A wrapped [`RotAssembly`].
    Rot(RotAssembly),
}

impl Assembly {
    /// Sets the role of the component (stator or rotor).
    ///
    /// See [`AssemblyExt::is_stator`] for details and examples.
    pub fn set_is_stator(&mut self, is_stator: bool) {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.set_is_stator(is_stator),
            Self::Lin(lin_assembly) => lin_assembly.set_is_stator(is_stator),
        }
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
        match self {
            Self::Rot(rot_assembly) => rot_assembly.enable_caching(enable),
            Self::Lin(lin_assembly) => lin_assembly.enable_caching(enable),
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
        match self {
            Self::Rot(rot_assembly) => rot_assembly.set_core_air_gap(core_air_gap),
            Self::Lin(lin_assembly) => lin_assembly.set_core_air_gap(core_air_gap),
        }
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
        match self {
            Self::Rot(rot_assembly) => rot_assembly.set_effective_air_gap(effective_air_gap),
            Self::Lin(lin_assembly) => lin_assembly.set_effective_air_gap(effective_air_gap),
        }
    }
}

impl From<RotAssembly> for Assembly {
    fn from(value: RotAssembly) -> Self {
        Self::Rot(value)
    }
}

impl From<LinAssembly> for Assembly {
    fn from(value: LinAssembly) -> Self {
        Self::Lin(value)
    }
}

impl crate::private::Sealed for Assembly {}

impl ToBoundingBox for Assembly {
    fn bounding_box(&self) -> BoundingBox {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.bounding_box(),
            Self::Lin(lin_assembly) => lin_assembly.bounding_box(),
        }
    }
}

impl AssemblyExt for Assembly {
    type Core<'a> = CoreRef<'a>;

    fn core(&self) -> Self::Core<'_> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.core().as_core_ref(),
            Self::Lin(lin_assembly) => lin_assembly.core().as_core_ref(),
        }
    }

    fn core_ref<'a>(&'a self) -> CoreRef<'a> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.core_ref(),
            Self::Lin(lin_assembly) => lin_assembly.core_ref(),
        }
    }

    fn winding(&self) -> Option<&dyn Winding> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.winding(),
            Self::Lin(lin_assembly) => lin_assembly.winding(),
        }
    }

    fn interior_magnet_assemblies(&self) -> &[MagnetAssembly] {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.interior_magnet_assemblies(),
            Self::Lin(lin_assembly) => lin_assembly.interior_magnet_assemblies(),
        }
    }

    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.surface_magnet_assembly(),
            Self::Lin(lin_assembly) => lin_assembly.surface_magnet_assembly(),
        }
    }

    fn sleeve<'b>(&'b self) -> Option<Sleeve<'b>> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.sleeve(),
            Self::Lin(lin_assembly) => lin_assembly.sleeve(),
        }
    }

    fn config(&self) -> &AssemblyConfig {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.config(),
            Self::Lin(lin_assembly) => lin_assembly.config(),
        }
    }

    fn pole_coverage(&self) -> f64 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.pole_coverage(),
            Self::Lin(lin_assembly) => lin_assembly.pole_coverage(),
        }
    }

    fn core_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.core_mass(),
            Self::Lin(lin_assembly) => lin_assembly.core_mass(),
        }
    }

    fn sleeve_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.sleeve_mass(),
            Self::Lin(lin_assembly) => lin_assembly.sleeve_mass(),
        }
    }

    fn winding_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.winding_mass(),
            Self::Lin(lin_assembly) => lin_assembly.winding_mass(),
        }
    }

    fn surface_magnets_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.surface_magnets_mass(),
            Self::Lin(lin_assembly) => lin_assembly.surface_magnets_mass(),
        }
    }

    fn interior_magnets_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.interior_magnets_mass(),
            Self::Lin(lin_assembly) => lin_assembly.interior_magnets_mass(),
        }
    }

    fn is_symmetric(&self) -> bool {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.is_symmetric(),
            Self::Lin(lin_assembly) => lin_assembly.is_symmetric(),
        }
    }

    fn pole_pairs(&self) -> NonZeroU16 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.pole_pairs(),
            Self::Lin(lin_assembly) => lin_assembly.pole_pairs(),
        }
    }

    fn slots(&self) -> u16 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.slots(),
            Self::Lin(lin_assembly) => lin_assembly.slots(),
        }
    }

    fn phases(&self) -> u16 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.phases(),
            Self::Lin(lin_assembly) => lin_assembly.phases(),
        }
    }

    fn num_surface_magnets(&self) -> usize {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.num_surface_magnets(),
            Self::Lin(lin_assembly) => lin_assembly.num_surface_magnets(),
        }
    }

    fn flux_linkage_per_air_gap_flux_density(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> Area {
        match self {
            Self::Rot(rot_assembly) => {
                rot_assembly.flux_linkage_per_air_gap_flux_density(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                lin_assembly.flux_linkage_per_air_gap_flux_density(phase, spatial_order)
            }
        }
    }

    fn current_to_electric_loading_conversion_factor(&self, phase: NonZeroU16) -> ReciprocalLength {
        match self {
            Self::Rot(rot_assembly) => {
                rot_assembly.current_to_electric_loading_conversion_factor(phase)
            }
            Self::Lin(lin_assembly) => {
                lin_assembly.current_to_electric_loading_conversion_factor(phase)
            }
        }
    }

    fn slot_opening_factor(&self, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.slot_opening_factor(spatial_order),
            Self::Lin(lin_assembly) => lin_assembly.slot_opening_factor(spatial_order),
        }
    }

    fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.winding_factor(phase, spatial_order),
            Self::Lin(lin_assembly) => lin_assembly.winding_factor(phase, spatial_order),
        }
    }

    fn end_winding_half_turn_length(&self, zone: Zone) -> Length {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.end_winding_half_turn_length(zone),
            Self::Lin(lin_assembly) => lin_assembly.end_winding_half_turn_length(zone),
        }
    }

    fn resistance(&self, phase: NonZeroU16) -> VarQuantity<ElectricalResistance> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.resistance(phase),
            Self::Lin(lin_assembly) => lin_assembly.resistance(phase),
        }
    }

    fn main_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.main_inductance(phase, spatial_order),
            Self::Lin(lin_assembly) => lin_assembly.main_inductance(phase, spatial_order),
        }
    }

    fn air_gap_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.air_gap_leakage_inductance(phase),
            Self::Lin(lin_assembly) => lin_assembly.air_gap_leakage_inductance(phase),
        }
    }

    fn end_winding_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.end_winding_leakage_inductance(phase),
            Self::Lin(lin_assembly) => lin_assembly.end_winding_leakage_inductance(phase),
        }
    }

    fn slot_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.slot_leakage_inductance(phase),
            Self::Lin(lin_assembly) => lin_assembly.slot_leakage_inductance(phase),
        }
    }

    fn as_assembly_ref(&self) -> AssemblyRef<'_> {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.into(),
            Self::Lin(lin_assembly) => lin_assembly.into(),
        }
    }

    #[cfg(feature = "caching")]
    fn caching_enabled(&self) -> bool {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.caching_enabled(),
            Self::Lin(lin_assembly) => lin_assembly.caching_enabled(),
        }
    }
}

/// A borrowing enum wrapping a [`LinAssembly`] or [`RotAssembly`] reference.
///
/// This enum is intended for cases where an assembly is needed but its type
/// (linear or rotary) is unknown until runtime. This enum provides a
/// type-erased wrapper that behaves like an assembly by implementing
/// [`AssemblyExt`]. Every method implementation looks like this:
///
/// ```ignore
/// fn pole_pairs(&self) -> NonZeroU16 {
///     match self {
///         Self::Rot(rot_assembly) => (*rot_assembly).pole_pairs(),
///         Self::Lin(lin_assembly) => (*lin_assembly).pole_pairs(),
///     }
/// }
/// ```
#[derive(Clone)]
pub enum AssemblyRef<'a> {
    /// A reference to a [`LinAssembly`].
    Lin(&'a LinAssembly),
    /// A reference to a [`RotAssembly`].
    Rot(&'a RotAssembly),
}

impl<'a> From<&'a RotAssembly> for AssemblyRef<'a> {
    fn from(value: &'a RotAssembly) -> Self {
        Self::Rot(value)
    }
}

impl<'a> From<&'a LinAssembly> for AssemblyRef<'a> {
    fn from(value: &'a LinAssembly) -> Self {
        Self::Lin(value)
    }
}

impl<'a> crate::private::Sealed for AssemblyRef<'a> {}

impl<'a> ToBoundingBox for AssemblyRef<'a> {
    fn bounding_box(&self) -> BoundingBox {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.bounding_box(),
            Self::Lin(lin_assembly) => lin_assembly.bounding_box(),
        }
    }
}

impl<'a> AssemblyExt for AssemblyRef<'a> {
    type Core<'b>
        = CoreRef<'b>
    where
        Self: 'b;

    fn core(&self) -> Self::Core<'_> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).core().as_core_ref(),
            Self::Lin(lin_assembly) => (*lin_assembly).core().as_core_ref(),
        }
    }

    fn core_ref<'b>(&'b self) -> CoreRef<'b> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).core_ref(),
            Self::Lin(lin_assembly) => (*lin_assembly).core_ref(),
        }
    }

    fn winding(&self) -> Option<&dyn Winding> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).winding(),
            Self::Lin(lin_assembly) => (*lin_assembly).winding(),
        }
    }

    fn interior_magnet_assemblies(&self) -> &[MagnetAssembly] {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).interior_magnet_assemblies(),
            Self::Lin(lin_assembly) => (*lin_assembly).interior_magnet_assemblies(),
        }
    }

    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).surface_magnet_assembly(),
            Self::Lin(lin_assembly) => (*lin_assembly).surface_magnet_assembly(),
        }
    }

    fn sleeve<'b>(&'b self) -> Option<Sleeve<'b>> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).sleeve(),
            Self::Lin(lin_assembly) => (*lin_assembly).sleeve(),
        }
    }

    fn config(&self) -> &AssemblyConfig {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).config(),
            Self::Lin(lin_assembly) => (*lin_assembly).config(),
        }
    }

    fn pole_coverage(&self) -> f64 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).pole_coverage(),
            Self::Lin(lin_assembly) => (*lin_assembly).pole_coverage(),
        }
    }

    fn core_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).core_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).core_mass(),
        }
    }

    fn sleeve_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).sleeve_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).sleeve_mass(),
        }
    }

    fn winding_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).winding_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).winding_mass(),
        }
    }

    fn surface_magnets_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).surface_magnets_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).surface_magnets_mass(),
        }
    }

    fn interior_magnets_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).interior_magnets_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).interior_magnets_mass(),
        }
    }

    fn is_symmetric(&self) -> bool {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).is_symmetric(),
            Self::Lin(lin_assembly) => (*lin_assembly).is_symmetric(),
        }
    }

    fn pole_pairs(&self) -> NonZeroU16 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).pole_pairs(),
            Self::Lin(lin_assembly) => (*lin_assembly).pole_pairs(),
        }
    }

    fn slots(&self) -> u16 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).slots(),
            Self::Lin(lin_assembly) => (*lin_assembly).slots(),
        }
    }

    fn phases(&self) -> u16 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).phases(),
            Self::Lin(lin_assembly) => (*lin_assembly).phases(),
        }
    }

    fn num_surface_magnets(&self) -> usize {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).num_surface_magnets(),
            Self::Lin(lin_assembly) => (*lin_assembly).num_surface_magnets(),
        }
    }

    fn flux_linkage_per_air_gap_flux_density(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> Area {
        match self {
            Self::Rot(rot_assembly) => {
                (*rot_assembly).flux_linkage_per_air_gap_flux_density(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                (*lin_assembly).flux_linkage_per_air_gap_flux_density(phase, spatial_order)
            }
        }
    }

    fn current_to_electric_loading_conversion_factor(&self, phase: NonZeroU16) -> ReciprocalLength {
        match self {
            Self::Rot(rot_assembly) => {
                (*rot_assembly).current_to_electric_loading_conversion_factor(phase)
            }
            Self::Lin(lin_assembly) => {
                (*lin_assembly).current_to_electric_loading_conversion_factor(phase)
            }
        }
    }

    fn slot_opening_factor(&self, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).slot_opening_factor(spatial_order),
            Self::Lin(lin_assembly) => (*lin_assembly).slot_opening_factor(spatial_order),
        }
    }

    fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).winding_factor(phase, spatial_order),
            Self::Lin(lin_assembly) => (*lin_assembly).winding_factor(phase, spatial_order),
        }
    }

    fn end_winding_half_turn_length(&self, zone: Zone) -> Length {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).end_winding_half_turn_length(zone),
            Self::Lin(lin_assembly) => (*lin_assembly).end_winding_half_turn_length(zone),
        }
    }

    fn resistance(&self, phase: NonZeroU16) -> VarQuantity<ElectricalResistance> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).resistance(phase),
            Self::Lin(lin_assembly) => (*lin_assembly).resistance(phase),
        }
    }

    fn main_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).main_inductance(phase, spatial_order),
            Self::Lin(lin_assembly) => (*lin_assembly).main_inductance(phase, spatial_order),
        }
    }

    fn air_gap_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).air_gap_leakage_inductance(phase),
            Self::Lin(lin_assembly) => (*lin_assembly).air_gap_leakage_inductance(phase),
        }
    }

    fn end_winding_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).end_winding_leakage_inductance(phase),
            Self::Lin(lin_assembly) => (*lin_assembly).end_winding_leakage_inductance(phase),
        }
    }

    fn slot_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).slot_leakage_inductance(phase),
            Self::Lin(lin_assembly) => (*lin_assembly).slot_leakage_inductance(phase),
        }
    }

    fn as_assembly_ref(&self) -> AssemblyRef<'_> {
        self.clone()
    }

    #[cfg(feature = "caching")]
    fn caching_enabled(&self) -> bool {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).caching_enabled(),
            Self::Lin(lin_assembly) => (*lin_assembly).caching_enabled(),
        }
    }
}

/// A borrowing enum wrapping a mutable [`LinAssembly`] or [`RotAssembly`]
/// reference.
///
/// This enum is intended for cases where an assembly is needed but its type
/// (linear or rotary) is unknown until runtime. This enum provides a
/// type-erased wrapper that behaves like an assembly by implementing
/// [`AssemblyExt`]. Every method implementation looks like this:
///
/// ```ignore
/// fn pole_pairs(&self) -> NonZeroU16 {
///     match self {
///         Self::Rot(rot_assembly) => (*rot_assembly).pole_pairs(),
///         Self::Lin(lin_assembly) => (*lin_assembly).pole_pairs(),
///     }
/// }
/// ```
pub enum AssemblyRefMut<'a> {
    /// A mutable reference to a [`LinAssembly`].
    Lin(&'a mut LinAssembly),
    /// A mutable reference to a [`RotAssembly`].
    Rot(&'a mut RotAssembly),
}

impl<'a> From<&'a mut RotAssembly> for AssemblyRefMut<'a> {
    fn from(value: &'a mut RotAssembly) -> Self {
        Self::Rot(value)
    }
}

impl<'a> From<&'a mut LinAssembly> for AssemblyRefMut<'a> {
    fn from(value: &'a mut LinAssembly) -> Self {
        Self::Lin(value)
    }
}

impl<'a> AssemblyRefMut<'a> {
    /// Sets the role of the component (stator or rotor).
    ///
    /// See [`AssemblyExt::is_stator`] for details and examples.
    pub fn set_is_stator(&mut self, is_stator: bool) {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).set_is_stator(is_stator),
            Self::Lin(lin_assembly) => (*lin_assembly).set_is_stator(is_stator),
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
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).set_core_air_gap(core_air_gap),
            Self::Lin(lin_assembly) => (*lin_assembly).set_core_air_gap(core_air_gap),
        }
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
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).set_effective_air_gap(effective_air_gap),
            Self::Lin(lin_assembly) => (*lin_assembly).set_effective_air_gap(effective_air_gap),
        }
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
        match self {
            AssemblyRefMut::Rot(rot_assembly) => (*rot_assembly).enable_caching(enable),
            AssemblyRefMut::Lin(lin_assembly) => (*lin_assembly).enable_caching(enable),
        }
    }
}

impl<'a> crate::private::Sealed for AssemblyRefMut<'a> {}

impl<'a> ToBoundingBox for AssemblyRefMut<'a> {
    fn bounding_box(&self) -> BoundingBox {
        match self {
            Self::Rot(rot_assembly) => rot_assembly.bounding_box(),
            Self::Lin(lin_assembly) => lin_assembly.bounding_box(),
        }
    }
}

impl<'a> AssemblyExt for AssemblyRefMut<'a> {
    type Core<'b>
        = CoreRef<'b>
    where
        Self: 'b;
    fn core(&self) -> Self::Core<'_> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).core().as_core_ref(),
            Self::Lin(lin_assembly) => (*lin_assembly).core().as_core_ref(),
        }
    }

    fn core_ref<'b>(&'b self) -> CoreRef<'b> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).core_ref(),
            Self::Lin(lin_assembly) => (*lin_assembly).core_ref(),
        }
    }

    fn winding(&self) -> Option<&dyn Winding> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).winding(),
            Self::Lin(lin_assembly) => (*lin_assembly).winding(),
        }
    }

    fn interior_magnet_assemblies(&self) -> &[MagnetAssembly] {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).interior_magnet_assemblies(),
            Self::Lin(lin_assembly) => (*lin_assembly).interior_magnet_assemblies(),
        }
    }

    fn surface_magnet_assembly(&self) -> Option<&MagnetAssembly> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).surface_magnet_assembly(),
            Self::Lin(lin_assembly) => (*lin_assembly).surface_magnet_assembly(),
        }
    }

    fn sleeve<'b>(&'b self) -> Option<Sleeve<'b>> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).sleeve(),
            Self::Lin(lin_assembly) => (*lin_assembly).sleeve(),
        }
    }

    fn config(&self) -> &AssemblyConfig {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).config(),
            Self::Lin(lin_assembly) => (*lin_assembly).config(),
        }
    }

    fn pole_coverage(&self) -> f64 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).pole_coverage(),
            Self::Lin(lin_assembly) => (*lin_assembly).pole_coverage(),
        }
    }

    fn core_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).core_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).core_mass(),
        }
    }

    fn sleeve_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).sleeve_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).sleeve_mass(),
        }
    }

    fn winding_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).winding_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).winding_mass(),
        }
    }

    fn surface_magnets_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).surface_magnets_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).surface_magnets_mass(),
        }
    }

    fn interior_magnets_mass(&self) -> &VarQuantity<Mass> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).interior_magnets_mass(),
            Self::Lin(lin_assembly) => (*lin_assembly).interior_magnets_mass(),
        }
    }

    fn is_symmetric(&self) -> bool {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).is_symmetric(),
            Self::Lin(lin_assembly) => (*lin_assembly).is_symmetric(),
        }
    }

    fn pole_pairs(&self) -> NonZeroU16 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).pole_pairs(),
            Self::Lin(lin_assembly) => (*lin_assembly).pole_pairs(),
        }
    }

    fn slots(&self) -> u16 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).slots(),
            Self::Lin(lin_assembly) => (*lin_assembly).slots(),
        }
    }

    fn phases(&self) -> u16 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).phases(),
            Self::Lin(lin_assembly) => (*lin_assembly).phases(),
        }
    }

    fn num_surface_magnets(&self) -> usize {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).num_surface_magnets(),
            Self::Lin(lin_assembly) => (*lin_assembly).num_surface_magnets(),
        }
    }

    fn flux_linkage_per_air_gap_flux_density(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> Area {
        match self {
            Self::Rot(rot_assembly) => {
                (*rot_assembly).flux_linkage_per_air_gap_flux_density(phase, spatial_order)
            }
            Self::Lin(lin_assembly) => {
                (*lin_assembly).flux_linkage_per_air_gap_flux_density(phase, spatial_order)
            }
        }
    }

    fn current_to_electric_loading_conversion_factor(&self, phase: NonZeroU16) -> ReciprocalLength {
        match self {
            Self::Rot(rot_assembly) => {
                (*rot_assembly).current_to_electric_loading_conversion_factor(phase)
            }
            Self::Lin(lin_assembly) => {
                (*lin_assembly).current_to_electric_loading_conversion_factor(phase)
            }
        }
    }

    fn slot_opening_factor(&self, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).slot_opening_factor(spatial_order),
            Self::Lin(lin_assembly) => (*lin_assembly).slot_opening_factor(spatial_order),
        }
    }

    fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).winding_factor(phase, spatial_order),
            Self::Lin(lin_assembly) => (*lin_assembly).winding_factor(phase, spatial_order),
        }
    }

    fn end_winding_half_turn_length(&self, zone: Zone) -> Length {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).end_winding_half_turn_length(zone),
            Self::Lin(lin_assembly) => (*lin_assembly).end_winding_half_turn_length(zone),
        }
    }

    fn resistance(&self, phase: NonZeroU16) -> VarQuantity<ElectricalResistance> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).resistance(phase),
            Self::Lin(lin_assembly) => (*lin_assembly).resistance(phase),
        }
    }

    fn main_inductance(
        &self,
        phase: NonZeroU16,
        spatial_order: SpatialOrder,
    ) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).main_inductance(phase, spatial_order),
            Self::Lin(lin_assembly) => (*lin_assembly).main_inductance(phase, spatial_order),
        }
    }

    fn air_gap_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).air_gap_leakage_inductance(phase),
            Self::Lin(lin_assembly) => (*lin_assembly).air_gap_leakage_inductance(phase),
        }
    }

    fn end_winding_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).end_winding_leakage_inductance(phase),
            Self::Lin(lin_assembly) => (*lin_assembly).end_winding_leakage_inductance(phase),
        }
    }

    fn slot_leakage_inductance(&self, phase: NonZeroU16) -> VarQuantity<Inductance> {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).slot_leakage_inductance(phase),
            Self::Lin(lin_assembly) => (*lin_assembly).slot_leakage_inductance(phase),
        }
    }

    fn as_assembly_ref(&self) -> AssemblyRef<'_> {
        match self {
            Self::Rot(rot_assembly) => (&**rot_assembly).into(),
            Self::Lin(lin_assembly) => (&**lin_assembly).into(),
        }
    }

    #[cfg(feature = "caching")]
    fn caching_enabled(&self) -> bool {
        match self {
            Self::Rot(rot_assembly) => (*rot_assembly).caching_enabled(),
            Self::Lin(lin_assembly) => (*lin_assembly).caching_enabled(),
        }
    }
}

/// Implements [`AssemblyExt::slot_fill_factor_conductor_at`] and
/// [`AssemblyExt::slot_fill_factor_overall_at`].
fn slot_fill_factor_at<T: AssemblyExt + ?Sized>(
    assembly: &T,
    slot: u16,
    function: impl Fn(&dyn Wire, Area, std::num::NonZeroUsize) -> f64,
) -> Option<f64> {
    let winding = assembly.winding()?;

    if slot >= winding.slots().get() {
        return None;
    }

    let layers = winding.layers().get();

    let sum_sff: f64 = (0..layers)
        .into_iter()
        .map(|layer| {
            let zone = Zone::new(slot, layer);
            if let Some(c) = winding.coil_at(zone)
                && let Some(zone_area) = assembly
                    .core()
                    .winding_zone_at(&winding.coil_layout(), zone)
                    .map(|c| Area::new::<square_meter>(c.area()))
            {
                return function(&**c.wire(), zone_area, c.turns());
            }
            0.0
        })
        .sum();

    Some(sum_sff / f64::from(layers))
}
