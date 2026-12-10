//! This module provides [`MachineExt`] which defines the common interface of
//! all electric machines. See [crate::machine] for details.

use num::Zero;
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
use serde::{Deserialize, Serialize};

#[cfg(feature = "serde")]
use deserialize_untagged_verbose_error::DeserializeUntaggedVerboseError;

/**
A linear or angular velocity.

This is a simple wrapper around either [`Velocity`] or [`AngularVelocity`] which
is returned by the [`MachineExt::lin_or_rot_velocity`] method. It covers the
velocity types for [`LinMachine`] and [`RotMachine`].
 */
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum LinOrRotVelocity {
    /// A linear velocity, unit length / time.
    Lin(Velocity),
    /// An angular velocity, unit radian / time
    Rot(AngularVelocity),
}

impl LinOrRotVelocity {
    /// Returns the wrapped [`Velocity`], if `self` is the
    /// [`LinOrRotVelocity::Lin`] variant.
    pub fn lin(&self) -> Option<Velocity> {
        match self {
            LinOrRotVelocity::Lin(speed) => return Some(*speed),
            LinOrRotVelocity::Rot(_) => return None,
        }
    }

    /// Returns the wrapped [`AngularVelocity`], if `self` is the
    /// [`LinOrRotVelocity::Rot`] variant.
    pub fn rot(&self) -> Option<AngularVelocity> {
        match self {
            LinOrRotVelocity::Lin(_) => return None,
            LinOrRotVelocity::Rot(speed) => return Some(*speed),
        }
    }

    /// Returns whether the wrapped quantity is zero.
    ///
    /// This method calls [`Zero::is_zero`] on the wrapped quantity.
    pub fn is_zero(&self) -> bool {
        match self {
            LinOrRotVelocity::Lin(speed) => {
                return speed.get::<uom::si::velocity::meter_per_second>().is_zero();
            }
            LinOrRotVelocity::Rot(speed) => {
                return speed
                    .get::<uom::si::angular_velocity::revolution_per_minute>()
                    .is_zero();
            }
        }
    }
}

impl From<Velocity> for LinOrRotVelocity {
    fn from(value: Velocity) -> Self {
        return LinOrRotVelocity::Lin(value);
    }
}

impl From<AngularVelocity> for LinOrRotVelocity {
    fn from(value: AngularVelocity) -> Self {
        return LinOrRotVelocity::Rot(value);
    }
}

impl From<LinOrRotVelocity> for LinOrRot {
    fn from(value: LinOrRotVelocity) -> Self {
        match value {
            LinOrRotVelocity::Lin(_) => LinOrRot::Lin,
            LinOrRotVelocity::Rot(_) => LinOrRot::Rot,
        }
    }
}

/**
A sealed trait providing a common interface for the [`RotMachine`] and
[`LinMachine`] types as well as the [`Machine`], [`AssemblyRef`] and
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
    /// A reference to the assembly types associated with this machine
    /// This is a [`RotAssembly`](crate::assembly::RotAssembly) for
    /// [`RotMachine`] and a [`LinAssembly`](crate::assembly::LinAssembly) for
    /// [`LinMachine`]. The assembly enums use [`CoreRef`], a borrowing enum
    /// over both core types.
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

    /// Returns the linear or or angular velocity of the machine (depending on
    /// its type from the fundamental stator and rotor current frequencies.
    ///
    /// This method delegates to either
    /// [`LinMachine::linear_velocity`] or [`RotMachine::angular_velocity`]. If
    /// there is no winding in stator or rotor, the corresponding frequency is
    /// set to zero.
    fn lin_or_rot_velocity(
        &self,
        stator_frequency: Frequency,
        rotor_frequency: Frequency,
    ) -> LinOrRotVelocity;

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

    /// Returns if the machine operates synchronously in steady-state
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
/// This enum is meant for use cases where a machine is needed but the type
/// (linear or rotary) is unknown until runtime. This enum provides a
/// type-erased wrapper which “behaves like” a machine by implementing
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

    fn lin_or_rot_velocity(
        &self,
        stator_frequency: Frequency,
        rotor_frequency: Frequency,
    ) -> LinOrRotVelocity {
        match self {
            Self::Rot(rot_machine) => {
                rot_machine.lin_or_rot_velocity(stator_frequency, rotor_frequency)
            }
            Self::Lin(lin_machine) => {
                lin_machine.lin_or_rot_velocity(stator_frequency, rotor_frequency)
            }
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
/// This enum is meant for use cases where a machine is needed but the type
/// (linear or rotary) is unknown until runtime. This enum provides a
/// type-erased wrapper which “behaves like” a machine by implementing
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

    fn lin_or_rot_velocity(
        &self,
        stator_frequency: Frequency,
        rotor_frequency: Frequency,
    ) -> LinOrRotVelocity {
        match self {
            Self::Rot(rot_machine) => {
                (*rot_machine).lin_or_rot_velocity(stator_frequency, rotor_frequency)
            }
            Self::Lin(lin_machine) => {
                (*lin_machine).lin_or_rot_velocity(stator_frequency, rotor_frequency)
            }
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
/// This enum is meant for use cases where a machine is needed but the type
/// (linear or rotary) is unknown until runtime. This enum provides a
/// type-erased wrapper which “behaves like” a machine by implementing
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

    fn lin_or_rot_velocity(
        &self,
        stator_frequency: Frequency,
        rotor_frequency: Frequency,
    ) -> LinOrRotVelocity {
        match self {
            Self::Rot(rot_machine) => {
                (*rot_machine).lin_or_rot_velocity(stator_frequency, rotor_frequency)
            }
            Self::Lin(lin_machine) => {
                (*lin_machine).lin_or_rot_velocity(stator_frequency, rotor_frequency)
            }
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
