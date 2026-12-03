use num::Zero;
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

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum LinearOrAngularVelocity {
    Lin(Velocity),
    Angular(AngularVelocity),
}

impl LinearOrAngularVelocity {
    pub fn rot(&self) -> Option<AngularVelocity> {
        match self {
            LinearOrAngularVelocity::Lin(_) => return None,
            LinearOrAngularVelocity::Angular(speed) => return Some(*speed),
        }
    }

    pub fn lin(&self) -> Option<Velocity> {
        match self {
            LinearOrAngularVelocity::Lin(speed) => return Some(*speed),
            LinearOrAngularVelocity::Angular(_) => return None,
        }
    }

    pub fn lin_or_rot(&self) -> LinOrRot {
        match self {
            LinearOrAngularVelocity::Angular(_) => LinOrRot::Rot,
            LinearOrAngularVelocity::Lin(_) => LinOrRot::Lin,
        }
    }

    pub fn is_zero(&self) -> bool {
        match self {
            LinearOrAngularVelocity::Lin(speed) => {
                return speed.get::<uom::si::velocity::meter_per_second>().is_zero();
            }
            LinearOrAngularVelocity::Angular(speed) => {
                return speed
                    .get::<uom::si::angular_velocity::revolution_per_minute>()
                    .is_zero();
            }
        }
    }
}

impl From<Velocity> for LinearOrAngularVelocity {
    fn from(value: Velocity) -> Self {
        return LinearOrAngularVelocity::Lin(value);
    }
}

impl From<AngularVelocity> for LinearOrAngularVelocity {
    fn from(value: AngularVelocity) -> Self {
        return LinearOrAngularVelocity::Angular(value);
    }
}

pub trait MachineExt: crate::private::Sealed + planar_geo::prelude::ToBoundingBox {
    type Assembly<'a>: AssemblyExt
    where
        Self: 'a;

    fn name(&self) -> &str;

    fn stator(&self) -> Self::Assembly<'_>;

    fn rotor(&self) -> Self::Assembly<'_>;

    /**
    Calculate the linear or or angular velocity of the motor (depending on
    whether it is a linear or a rotary motor) from the electrical stator and
    rotor frequencies.  */
    fn lin_or_rot_velocity(
        &self,
        stator_frequency: Frequency,
        rotor_frequency: Frequency,
    ) -> LinearOrAngularVelocity;

    /// Calculate the geometrical air gap (the actual "free" space between the
    /// two components)
    fn geometric_air_gap(&self) -> Length;

    fn skew_factor(&self, spatial_order: SpatialOrder) -> f64;

    fn as_machine_ref(&self) -> MachineRef<'_>;

    // ===================================================================

    fn lin_or_rot(&self) -> LinOrRot {
        self.stator().lin_or_rot()
    }

    /// Calculate the distance between the stator and the rotor core. If both
    /// cores are smooth, this is equal to the effective air gap.
    fn core_air_gap(&self) -> Length {
        self.stator().core_air_gap()
    }

    /// Calculate the magnetically effective air gap (with consideration of the
    /// Carter factor).
    fn effective_air_gap(&self) -> Length {
        self.stator().effective_air_gap()
    }

    fn is_symmetric(&self) -> bool {
        self.stator().is_symmetric() && self.rotor().is_symmetric()
    }

    fn pole_pairs(&self) -> NonZeroU16 {
        return self.stator().pole_pairs();
    }

    /**
    Check if the motor operates asynchronously or synchronously in steady-state conditions.
    The motor runs asynchronously if the following conditions are true:
    1) Rotor has a winding
    2) Rotor has no surface magnets
    3) Rotor has no flux barrier
     */
    fn is_synchronous(&self) -> bool {
        self.rotor().surface_magnet_assembly().is_some()
            || self.rotor().core().flux_barrier().is_some()
            || self.rotor().winding().is_none()
    }

    /// Returns the resulting skew angle of both components. If both components
    /// are skewed by the same angle, the resulting angle is zero, since the
    /// coils / magnets of both stator are aligned along the axial length.
    fn skew_angle(&self) -> f64 {
        let skew_angle_stator = match self.stator().core().as_core_ref() {
            CoreRef::Lin(c) => c.skew_angle(),
            CoreRef::Rot(c) => c.skew_angle(),
        };
        let skew_angle_rotor = match self.rotor().core().as_core_ref() {
            CoreRef::Lin(c) => c.skew_angle(),
            CoreRef::Rot(c) => c.skew_angle(),
        };
        return skew_angle_stator - skew_angle_rotor;
    }

    fn carter_factor(&self) -> f64 {
        return self.stator().carter_factor() * self.rotor().carter_factor();
    }

    fn mass(&self) -> VarQuantity<Mass> {
        return self.stator().mass() + self.rotor().mass();
    }
}

#[derive(Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, DeserializeUntaggedVerboseError))]
pub enum Machine {
    Rot(RotMachine),
    Lin(LinMachine),
}

impl Machine {
    pub fn set_name(&mut self, name: String) {
        match self {
            Self::Rot(rot_machine) => rot_machine.set_name(name),
            Self::Lin(lin_machine) => lin_machine.set_name(name),
        }
    }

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

impl planar_geo::prelude::ToBoundingBox for Machine {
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
    ) -> LinearOrAngularVelocity {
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

#[derive(Clone)]
pub enum MachineRef<'a> {
    Rot(&'a RotMachine),
    Lin(&'a LinMachine),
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

impl<'a> planar_geo::prelude::ToBoundingBox for MachineRef<'a> {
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
    ) -> LinearOrAngularVelocity {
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

pub enum MachineRefMut<'a> {
    Rot(&'a mut RotMachine),
    Lin(&'a mut LinMachine),
}

impl<'a> MachineRefMut<'a> {
    pub fn set_name(&mut self, name: String) {
        match self {
            Self::Rot(rot_machine) => (*rot_machine).set_name(name),
            Self::Lin(lin_machine) => (*lin_machine).set_name(name),
        }
    }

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

impl<'a> planar_geo::prelude::ToBoundingBox for MachineRefMut<'a> {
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
    ) -> LinearOrAngularVelocity {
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
