//! This module provides [`MachineExt`], which defines the common interface for
//! all electric machines. See [crate::machine] for details.

use planar_geo::prelude::ToBoundingBox;
#[cfg(feature = "serde")]
use serde_mosaic::DatabaseEntry;
use std::num::NonZeroU16;
use stem_core::LinOrRot;

use stem_winding::prelude::*;

use crate::{
    assembly::{AssemblyExt, AssemblyRef},
    machine::{LinMachine, RotMachine},
};

#[cfg(feature = "serde")]
use serde::Serialize;

#[cfg(feature = "serde")]
use deserialize_untagged_verbose_error::DeserializeUntaggedVerboseError;

/**
A sealed trait providing a common interface for the [`RotMachine`] and
[`LinMachine`] types as well as the [`Machine`], [`MachineRef`] and
[`MachineRefMut`] enums. It enables polymorphic access to shared machine
functionality while restricting implementations to the intended machine
types.

# Bounding box

Every implementor of this trait also implements [`ToBoundingBox`]. The
[`bounding_box`](ToBoundingBox::bounding_box) of a machine is the union of the
bounding boxes of stator and rotor (every assembly type also implements
[`ToBoundingBox`]).

See the [module-level documentation](crate::machine) for an overview.
 */
pub trait MachineExt: crate::private::Sealed + ToBoundingBox {
    /// A reference to the assembly type associated with this machine.
    /// This is a [`RotAssembly`](crate::assembly::RotAssembly) for
    /// [`RotMachine`] and a [`LinAssembly`](crate::assembly::LinAssembly) for
    /// [`LinMachine`]. For the [`Machine`] enums, it is an [`AssemblyRef`], a
    /// borrowing enum over both assembly types.
    type Assembly<'a>: AssemblyExt
    where
        Self: 'a;

    /// Returns the name of the machine.
    ///  
    /// Owning machine types ([`LinMachine`], [`RotMachine`] and [`Machine`])
    /// implement the [`DatabaseEntry`] trait if the `serde` feature is enabled.
    /// This name is used for the filename when serializing them to a database.
    ///
    /// The name can be changed at runtime, see [`LinMachine::set_name`],
    /// [`RotMachine::set_name`] and [`Machine::set_name`].
    fn name(&self) -> &str;

    /// Returns a reference to the stator assembly.
    ///
    /// The concrete core type depends on the assembly type. See
    /// [`MachineExt::Assembly`].
    fn stator(&self) -> Self::Assembly<'_>;

    /// Returns a reference to the rotor assembly.
    ///
    /// The concrete core type depends on the assembly type. See
    /// [`MachineExt::Assembly`].
    fn rotor(&self) -> Self::Assembly<'_>;

    /// Returns the geometrical air gap, which is the minimum distance between
    /// the stator and the rotor component.
    ///
    /// This value is primarily relevant for manufacturing considerations and
    /// ensuring sufficient clearance to avoid collisions between stator and
    /// rotor. See the [module-level documentation](crate::machine) for details
    /// and for a comparison to [`MachineExt::core_air_gap`] and
    /// [`MachineExt::effective_air_gap`].
    fn geometric_air_gap(&self) -> Length;

    /// Returns the total skew factor resulting from both stator and rotor
    /// skewing for the given `spatial_order`.
    ///
    /// This method is implemented with the [`skew_factor`] function from the
    /// [stem_core] crate using the following arguments:
    /// - `skew_angle`: [`MachineExt::skew_angle`]
    /// - `num_segments`: Sum of stator core and rotor core
    ///   [`num_segments`](CoreExt::num_segments).
    /// - `pole_pairs`: [`MachineExt::pole_pairs`]
    /// - `spatial_order`: Second argument to this method.
    ///
    /// If caching is enabled, this method first checks whether a cached value
    /// exists for the given `spatial_order`. If so, it returns that value;
    /// otherwise, it calculates the value and stores it in the cache. See
    /// the [module-level documentation](crate::machine) for details.
    fn skew_factor(&self, spatial_order: SpatialOrder) -> f64;

    /// Converts the reference of `self` into a [`MachineRef`] enum.
    ///
    /// The [`MachineRef`] enum acts as a type-erased wrapper around the
    /// machine, allowing for dynamic dispatch and polymorphism. This can be
    /// useful when using a machine as an argument for a trait object method.
    fn as_machine_ref(&self) -> MachineRef<'_>;

    // ===================================================================

    /// Returns the angular velocity for the given stator and rotor fundamental
    /// current frequencies.
    ///
    /// In [\[1\]](#angular_velocity_1), the following relationship between the
    /// stator and rotor current frequencies `fs` and `fr` for the fundamental
    /// [`pole_pairs`](MachineExt::pole_pairs) number `p` is given:
    ///
    /// `2π * fr = 2π * fs (1 - p (1 - s))` [\[1\]](#angular_velocity_1), eq.
    /// (2.63)
    ///
    /// This equation can be rewritten as:
    ///
    /// `2π * (fs - fr) / p = 2π * fs * (1 - s)`
    ///
    /// The term `2π * fs * (1 - s)` is the rotor mechanical angular rotating
    /// frequency / velocity `2π * fm`, see [\[1\]](#angular_velocity_1), p. 91.
    /// Therefore, the equation can be simplified to:
    ///
    /// `2π * fm = 2π * (fs - fr) / p`
    ///
    /// If there is no winding in stator or rotor, the corresponding frequency
    /// is set to zero.
    ///
    /// # Literature
    /// <a id="angular_velocity_1">\[1\]</a>
    /// Pyrhönen, J., Jokinen, T., Hrabovcová, V.: Design of rotating electrical
    /// machines, 1st edition, John Wiley & Sons, 2008
    ///
    /// # Examples
    ///
    /// ```
    /// use std::{num::NonZeroU16, sync::Arc};
    ///
    /// use approxim::assert_abs_diff_eq;
    ///
    /// use stem_machine::prelude::*;
    ///
    /// let core = LinCore::new(LinCoreBuilder {
    ///     axial_length: Length::new::<millimeter>(100.0),
    ///     axial_coil_overhang: Length::new::<millimeter>(0.0),
    ///     skew_angle: 0.0,
    ///     iron_fill_factor: 0.95,
    ///     material: Arc::new(Material::default()),
    ///     pole_pairs: NonZeroU16::new(2).expect("not zero"),
    ///     air_gap: Box::new(PlainAirGap {
    ///         air_gap_winding_height: Length::new::<millimeter>(1.0),
    ///         num_segments: 0,
    ///         winding_coverage: 0.5,
    ///         starts_in_slot_middle: true,
    ///         slots: 12,
    ///     }),
    ///     flux_barrier: None,
    ///     height: Length::new::<millimeter>(20.0),
    ///     width: Length::new::<millimeter>(200.0),
    /// })
    /// .expect("valid core");
    /// let winding = DistributedWinding::new(DistributedMinimalBuilder {
    ///     slots: NonZeroU16::new(12).expect("not zero"),
    ///     pole_pairs: NonZeroU16::new(2).expect("not zero"),
    ///     phases: NonZeroU16::new(3).expect("not zero"),
    ///     layers: NonZeroU16::new(1).expect("not zero"),
    ///     winding_table_constructor: WindingTableConstructor::Tingley,
    ///     coil_throw_reduction: 0,
    ///     zone_shift: 0,
    /// }).expect("valid winding");
    ///
    /// let mut machine = LinMachine::new(
    ///     "Linear machine".into(),
    ///     LinAssembly::new(core.clone(), Some(Arc::new(winding.clone())), None, None).expect("valid assembly"),
    ///     LinAssembly::new(core, Some(Arc::new(winding)), None, None).expect("valid assembly"),
    ///     Length::new::<millimeter>(2.0)
    /// ).expect("valid machine");
    ///
    /// // Rotor frequency is 10 % of the stator frequency (slip of 0.1):
    /// let velo = machine.angular_velocity(Frequency::new::<hertz>(50.0), Frequency::new::<hertz>(5.0));
    ///
    /// assert_abs_diff_eq!(velo.get::<radian_per_second>(), 141.371, epsilon = 1e-3);
    /// ```
    fn angular_velocity(
        &self,
        stator_frequency: Frequency,
        rotor_frequency: Frequency,
    ) -> AngularVelocity {
        // Ignore frequencies where the corresponding component has no winding.
        let ks = self.stator().winding().is_some() as i32 as f64;
        let kr = self.rotor().winding().is_some() as i32 as f64;

        let mechanical_frequency =
            (stator_frequency * ks - rotor_frequency * kr) / f64::from(self.pole_pairs().get());
        (std::f64::consts::TAU * mechanical_frequency).into()
    }

    /// Returns whether the machine is rotary or linear.
    fn lin_or_rot(&self) -> LinOrRot {
        self.stator().lin_or_rot()
    }

    /// Returns the geometrical air gap between the stator and rotor core.
    ///
    /// This value is primarily used for determining the
    /// [`effective_air_gap`](MachineExt::effective_air_gap). See the
    /// [module-level documentation](crate::machine) for details
    /// and for a comparison to [`MachineExt::geometric_air_gap`] and
    /// [`MachineExt::effective_air_gap`].
    fn core_air_gap(&self) -> Length {
        self.stator().core_air_gap()
    }

    /// Returns the magnetically effective air gap between the stator and rotor
    /// core.
    ///
    /// This value is used to determine the magnetic resistance / reluctance for
    /// a magnetic flux crossing the air gap. ee the
    /// [module-level documentation](crate::machine) for details
    /// and for a comparison to [`MachineExt::geometric_air_gap`] and
    /// [`MachineExt::effective_air_gap`]. For the actual calculation of this
    /// value, see [`AssemblyExt::effective_air_gap`].
    fn effective_air_gap(&self) -> Length {
        self.stator().effective_air_gap()
    }

    /// Returns whether the machine is symmetric.
    ///
    /// The machine is symmetric if both stator and rotor are symmetric. See
    /// [`AssemblyExt::is_symmetric`] for details.
    fn is_symmetric(&self) -> bool {
        self.stator().is_symmetric() && self.rotor().is_symmetric()
    }

    /// Returns the number of pole pairs of the machine.
    ///
    /// At construction time, it is checked whether the number of
    /// [`pole_pairs`](AssemblyExt::pole_pairs) of stator and rotor is
    /// identical. If that is not the case, construction fails. Hence, this
    /// method simply returns the number of pole pairs of the stator.
    fn pole_pairs(&self) -> NonZeroU16 {
        self.stator().pole_pairs()
    }

    /// Returns whether the machine operates synchronously under steady-state
    /// conditions.
    ///
    /// The machine runs synchronously if at least one of the following is true:
    /// - The rotor has a
    ///   [`surface_magnet_assembly`](AssemblyExt::surface_magnet_assembly)
    /// - The rotor [`core`](AssemblyExt::core) has a
    ///   [`flux_barrier`](CoreExt::flux_barrier).
    /// - The rotor has no [`winding`](AssemblyExt::winding).
    ///
    /// Otherwise, it runs asynchronously.
    fn is_synchronous(&self) -> bool {
        self.rotor().surface_magnet_assembly().is_some()
            || self.rotor().core().flux_barrier().is_some()
            || self.rotor().winding().is_none()
    }

    /// Returns the resulting / superpositioned skew angle of stator and rotor.
    ///
    /// This value is the skew angle of the stator core minus the skew angle of
    /// the rotor core. In particular, if both skew angles are identical, the
    /// resulting angle is zero, since the alignment of the stator and rotor
    /// segments is identical.
    fn skew_angle(&self) -> f64 {
        self.stator().core().skew_angle() - self.rotor().core().skew_angle()
    }

    /// Returns the resulting carter factor of both stator and rotor.
    ///
    /// This is the product of the [`AssemblyExt::carter_factor`] for both
    /// stator and rotor:
    ///
    /// `kc = kc_s * kc_r`
    ///
    /// The product of `kc` and the [`core_air_gap`](MachineExt::core_air_gap)
    /// is the [`effective_air_gap`](MachineExt::effective_air_gap).
    fn carter_factor(&self) -> f64 {
        self.stator().carter_factor() * self.rotor().carter_factor()
    }

    /// Returns the total mass of the machine.
    ///
    /// This is the sum of [`AssemblyExt::mass`] for both stator and rotor.
    fn mass(&self) -> VarQuantity<Mass> {
        self.stator().mass() + self.rotor().mass()
    }
}

/// An owning enum wrapping a [`LinMachine`] or [`RotMachine`].
///
/// With `serde`, the representation is that of the contained machine,
/// without an additional `Lin` or `Rot` tag.
///
/// This enum is intended for cases where a machine is needed but its type
/// (linear or rotary) is unknown until runtime. This enum provides a
/// type-erased wrapper that behaves like a machine by implementing
/// [`MachineExt`]. Every method implementation looks like this:
///
/// ```ignore
/// fn pole_pairs(&self) -> NonZeroU16 {
///     match self {
///         Self::Rot(rot_machine) => rot_machine.pole_pairs(),
///         Self::Lin(lin_machine) => lin_machine.pole_pairs(),
///     }
/// }
/// ```
#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, DeserializeUntaggedVerboseError))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum Machine {
    /// A wrapped [`LinMachine`].
    Lin(LinMachine),
    /// A wrapped [`RotMachine`].
    Rot(RotMachine),
}

impl Machine {
    /// Sets a new [`name`](MachineExt::name) for the machine.
    pub fn set_name(&mut self, name: String) {
        match self {
            Self::Rot(rot_machine) => rot_machine.set_name(name),
            Self::Lin(lin_machine) => lin_machine.set_name(name),
        }
    }

    /// Enables / disables caching.
    ///
    /// This function enables / disables caching for some [`MachineExt`] methods
    /// like [`MachineExt::skew_factor`]. See the
    /// [module-level documentation](crate::machine) for details.
    ///
    /// Furthermore, this also enables / disables caching for both stator and
    /// rotor. The [assembly module](crate::assembly) has further information.
    ///
    /// Only available if the `caching` feature is enabled.
    #[cfg(feature = "caching")]
    pub fn enable_caching(&mut self, enable: bool) {
        match self {
            Self::Rot(rot_machine) => rot_machine.enable_caching(enable),
            Self::Lin(lin_machine) => lin_machine.enable_caching(enable),
        }
    }
}

impl From<RotMachine> for Machine {
    fn from(value: RotMachine) -> Self {
        Self::Rot(value)
    }
}

impl From<LinMachine> for Machine {
    fn from(value: LinMachine) -> Self {
        Self::Lin(value)
    }
}

impl crate::private::Sealed for Machine {}

impl ToBoundingBox for Machine {
    fn bounding_box(&self) -> planar_geo::prelude::BoundingBox {
        match self {
            Self::Rot(rot_machine) => rot_machine.bounding_box(),
            Self::Lin(lin_machine) => lin_machine.bounding_box(),
        }
    }
}

impl MachineExt for Machine {
    type Assembly<'a> = AssemblyRef<'a>;

    fn name(&self) -> &str {
        match self {
            Self::Rot(rot_machine) => MachineExt::name(rot_machine),
            Self::Lin(lin_machine) => MachineExt::name(lin_machine),
        }
    }

    fn stator(&self) -> Self::Assembly<'_> {
        match self {
            Self::Rot(rot_machine) => rot_machine.stator().into(),
            Self::Lin(lin_machine) => lin_machine.stator().into(),
        }
    }

    fn rotor(&self) -> Self::Assembly<'_> {
        match self {
            Self::Rot(rot_machine) => rot_machine.rotor().into(),
            Self::Lin(lin_machine) => lin_machine.rotor().into(),
        }
    }
    fn geometric_air_gap(&self) -> Length {
        match self {
            Self::Rot(rot_machine) => rot_machine.geometric_air_gap(),
            Self::Lin(lin_machine) => lin_machine.geometric_air_gap(),
        }
    }

    fn skew_factor(&self, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_machine) => rot_machine.skew_factor(spatial_order),
            Self::Lin(lin_machine) => lin_machine.skew_factor(spatial_order),
        }
    }

    fn as_machine_ref(&self) -> MachineRef<'_> {
        match self {
            Self::Rot(rot_machine) => rot_machine.into(),
            Self::Lin(lin_machine) => lin_machine.into(),
        }
    }
}

#[cfg(feature = "serde")]
#[typetag::serde]
impl DatabaseEntry for Machine {
    fn name(&self) -> &std::ffi::OsStr {
        match self {
            Machine::Rot(rot_machine) => DatabaseEntry::name(rot_machine),
            Machine::Lin(lin_machine) => DatabaseEntry::name(lin_machine),
        }
    }
}

/// A borrowing enum wrapping a [`LinMachine`] or [`RotMachine`] reference.
///
/// This enum is intended for cases where a machine is needed but its type
/// (linear or rotary) is unknown until runtime. This enum provides a
/// type-erased wrapper that behaves like a machine by implementing
/// [`MachineExt`]. Every method implementation looks like this:
///
/// ```ignore
/// fn pole_pairs(&self) -> NonZeroU16 {
///     match self {
///         Self::Rot(rot_machine) => (*rot_machine).pole_pairs(),
///         Self::Lin(lin_machine) => (*lin_machine).pole_pairs(),
///     }
/// }
/// ```
#[derive(Clone)]
pub enum MachineRef<'a> {
    /// A reference to a [`LinMachine`].
    Lin(&'a LinMachine),
    /// A reference to a [`RotMachine`].
    Rot(&'a RotMachine),
}

impl<'a> From<&'a RotMachine> for MachineRef<'a> {
    fn from(value: &'a RotMachine) -> Self {
        Self::Rot(value)
    }
}

impl<'a> From<&'a LinMachine> for MachineRef<'a> {
    fn from(value: &'a LinMachine) -> Self {
        Self::Lin(value)
    }
}

impl<'a> crate::private::Sealed for MachineRef<'a> {}

impl<'a> ToBoundingBox for MachineRef<'a> {
    fn bounding_box(&self) -> planar_geo::prelude::BoundingBox {
        match self {
            Self::Rot(rot_machine) => rot_machine.bounding_box(),
            Self::Lin(lin_machine) => lin_machine.bounding_box(),
        }
    }
}

impl<'a> MachineExt for MachineRef<'a> {
    type Assembly<'b>
        = AssemblyRef<'b>
    where
        Self: 'b;

    fn name(&self) -> &str {
        match self {
            Self::Rot(rot_machine) => MachineExt::name(*rot_machine),
            Self::Lin(lin_machine) => MachineExt::name(*lin_machine),
        }
    }

    fn stator(&self) -> Self::Assembly<'_> {
        match self {
            Self::Rot(rot_machine) => (*rot_machine).stator().into(),
            Self::Lin(lin_machine) => (*lin_machine).stator().into(),
        }
    }

    fn rotor(&self) -> Self::Assembly<'_> {
        match self {
            Self::Rot(rot_machine) => (*rot_machine).rotor().into(),
            Self::Lin(lin_machine) => (*lin_machine).rotor().into(),
        }
    }

    fn geometric_air_gap(&self) -> Length {
        match self {
            Self::Rot(rot_machine) => (*rot_machine).geometric_air_gap(),
            Self::Lin(lin_machine) => (*lin_machine).geometric_air_gap(),
        }
    }

    fn skew_factor(&self, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_machine) => (*rot_machine).skew_factor(spatial_order),
            Self::Lin(lin_machine) => (*lin_machine).skew_factor(spatial_order),
        }
    }

    fn as_machine_ref(&self) -> MachineRef<'_> {
        self.clone()
    }
}

/// A borrowing enum wrapping a mutable [`LinMachine`] or [`RotMachine`]
/// reference.
///
/// This enum is intended for cases where a machine is needed but its type
/// (linear or rotary) is unknown until runtime. This enum provides a
/// type-erased wrapper that behaves like a machine by implementing
/// [`MachineExt`]. Every method implementation looks like this:
///
/// ```ignore
/// fn pole_pairs(&self) -> NonZeroU16 {
///     match self {
///         Self::Rot(rot_machine) => (*rot_machine).pole_pairs(),
///         Self::Lin(lin_machine) => (*lin_machine).pole_pairs(),
///     }
/// }
/// ```
pub enum MachineRefMut<'a> {
    /// A mutable reference to a [`LinMachine`].
    Lin(&'a mut LinMachine),
    /// A mutable reference to a [`RotMachine`].
    Rot(&'a mut RotMachine),
}

impl<'a> MachineRefMut<'a> {
    /// Sets a new [`name`](MachineExt::name) for the machine.
    pub fn set_name(&mut self, name: String) {
        match self {
            Self::Rot(rot_machine) => (*rot_machine).set_name(name),
            Self::Lin(lin_machine) => (*lin_machine).set_name(name),
        }
    }

    /// Enables / disables caching.
    ///
    /// This function enables / disables caching for some [`MachineExt`] methods
    /// like [`MachineExt::skew_factor`]. See the
    /// [module-level documentation](crate::machine) for details.
    ///
    /// Furthermore, this also enables / disables caching for both stator and
    /// rotor. The [assembly module](crate::assembly) has further information.
    ///
    /// Only available if the `caching` feature is enabled.
    #[cfg(feature = "caching")]
    pub fn enable_caching(&mut self, enable: bool) {
        match self {
            Self::Rot(rot_machine) => (*rot_machine).enable_caching(enable),
            Self::Lin(lin_machine) => (*lin_machine).enable_caching(enable),
        }
    }
}

impl<'a> From<&'a mut RotMachine> for MachineRefMut<'a> {
    fn from(value: &'a mut RotMachine) -> Self {
        Self::Rot(value)
    }
}

impl<'a> From<&'a mut LinMachine> for MachineRefMut<'a> {
    fn from(value: &'a mut LinMachine) -> Self {
        Self::Lin(value)
    }
}

impl<'a> crate::private::Sealed for MachineRefMut<'a> {}

impl<'a> ToBoundingBox for MachineRefMut<'a> {
    fn bounding_box(&self) -> planar_geo::prelude::BoundingBox {
        match self {
            Self::Rot(rot_machine) => rot_machine.bounding_box(),
            Self::Lin(lin_machine) => lin_machine.bounding_box(),
        }
    }
}

impl<'a> MachineExt for MachineRefMut<'a> {
    type Assembly<'b>
        = AssemblyRef<'b>
    where
        Self: 'b;

    fn name(&self) -> &str {
        match self {
            Self::Rot(rot_machine) => MachineExt::name(*rot_machine),
            Self::Lin(lin_machine) => MachineExt::name(*lin_machine),
        }
    }

    fn stator(&self) -> Self::Assembly<'_> {
        match self {
            Self::Rot(rot_machine) => (*rot_machine).stator().into(),
            Self::Lin(lin_machine) => (*lin_machine).stator().into(),
        }
    }

    fn rotor(&self) -> Self::Assembly<'_> {
        match self {
            Self::Rot(rot_machine) => (*rot_machine).rotor().into(),
            Self::Lin(lin_machine) => (*lin_machine).rotor().into(),
        }
    }

    fn geometric_air_gap(&self) -> Length {
        match self {
            Self::Rot(rot_machine) => (*rot_machine).geometric_air_gap(),
            Self::Lin(lin_machine) => (*lin_machine).geometric_air_gap(),
        }
    }

    fn skew_factor(&self, spatial_order: SpatialOrder) -> f64 {
        match self {
            Self::Rot(rot_machine) => (*rot_machine).skew_factor(spatial_order),
            Self::Lin(lin_machine) => (*lin_machine).skew_factor(spatial_order),
        }
    }

    fn as_machine_ref(&self) -> MachineRef<'_> {
        match self {
            Self::Rot(rot_machine) => (&**rot_machine).into(),
            Self::Lin(lin_machine) => (&**lin_machine).into(),
        }
    }
}
