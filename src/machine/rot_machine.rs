use std::{f64::consts::PI, num::NonZeroU16};

use compare_variables::{Comparison, compare_variables};
use stem_winding::prelude::*;

use crate::assembly::{AssemblyExt, RotAssembly, Sleeve, SleeveDef};

#[cfg(feature = "caching")]
use super::MachineMapCache;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg(feature = "serde")]
use serde_mosaic::DatabaseEntry;

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct RotMachine {
    name: String,
    stator: RotAssembly,
    rotor: RotAssembly,
    #[cfg_attr(feature = "serde", serde(skip))]
    #[cfg(feature = "caching")]
    map_cache: Option<MachineMapCache>,
}

#[cfg(feature = "serde")]
impl DatabaseEntry for RotMachine {
    fn name(&self) -> &OsStr {
        self.name().as_ref()
    }

    fn folder_name() -> &'static OsStr {
        OsStr::new("motor")
    }
}

impl RotMachine {
    pub fn new(
        name: String,
        stator: ComponentRot,
        rotor: ComponentRot,
    ) -> stem_primitives::Result<Self> {
        if (stator.is_outer_part() && rotor.is_outer_part())
            || (!stator.is_outer_part() && !rotor.is_outer_part())
        {
            return Err(stem_primitives::ErrorType::Other("One of stator and rotor must be an outer part, the other one must be an inner part.".into()).into());
        }

        // Check if the stator has a winding
        if stator.winding().is_none() {
            return Err(stem_primitives::ErrorType::HasNoWinding("stator".into()).into());
        }

        // Both components may be skewed (skew angle != 0), but if one component is
        // staggered, the other must not be skewed.
        if stator.core_rot().num_segments() > 0 && rotor.core_rot().skew_angle() != 0.0 {
            return Err(stem_primitives::ErrorType::Other(
                "if the stator is segmented, the rotor must not be skewed".into(),
            )
            .into());
        }
        if rotor.core_rot().num_segments() > 0 && stator.core_rot().skew_angle() != 0.0 {
            return Err(stem_primitives::ErrorType::Other(
                "if the rotor is segmented, the stator must not be skewed".into(),
            )
            .into());
        }

        // Check if the number of pole pairs of stator and rotor are identical
        if stator.pole_pairs() != rotor.pole_pairs() {
            return Err(stem_primitives::ErrorType::Other(
                "stator and rotor must have the same number of pole pairs".into(),
            )
            .into());
        }

        let mut motor = Self {
            name,
            stator,
            rotor,
        };

        // Check if stator and rotor are intersecting
        if motor.geometrical_air_gap().get::<meter>() <= 0.0 {
            return Err(stem_primitives::ErrorType::Other(
                "stator and rotor are touching or intersecting.".into(),
            )
            .into());
        }

        // Calculate the effective air gap and set it for stator and rotor
        let core_air_gap = motor.core_air_gap();
        motor.stator.set_core_air_gap(core_air_gap);
        motor.rotor.set_core_air_gap(core_air_gap);

        let effective_air_gap = motor.effective_air_gap();
        motor.stator.set_effective_air_gap(effective_air_gap);
        motor.rotor.set_effective_air_gap(effective_air_gap);

        return Ok(motor);
    }

    /// Is true if the motor has an inner rotor and an outer stator
    pub fn has_outer_stator(&self) -> bool {
        return self.stator().is_outer_part();
    }

    /// Calculate the mean air gap radius from the magnetic air gap.
    pub fn mean_air_gap_radius(&self) -> Length {
        return 0.5 * (self.stator().air_gap_radius() + self.rotor().air_gap_radius());
    }

    /**
    Return an approximation for the steady state torque in Nm which can be expected for a well designed electrical machine defined by `self`.
    This is no simulation value, but rather an empirical value as described in [MVP08], section 9.1. It can therefore be used to get a quick
    estimation of the machine capabilities for preliminary designs without creating and solving a machine model from the motor.

    # Arguments
    * `electric_loading`: Electric loading of the stator winding in A/m. If no value is given, a default value of 30.000 A/m is assumed,
    which is the lower value for indirect air cooling from [MVP08], table 9.1.4. This should be seen as a rather conservative assumption.
    * `air_gap_induction_amp`: Air gap induction amplitude in T. If no value is given, a default value of 1.0 T is assumed
     */
    pub fn steady_state_torque_approximation(
        &self,
        electric_loading: Option<ElectricCurrentLoading>,
        air_gap_induction_amp: Option<MagneticFluxDensity>,
    ) -> Torque {
        return self
            .stator()
            .steady_state_torque_approximation(electric_loading, air_gap_induction_amp);
    }

    fn angular_velocity(
        &self,
        stator_frequency: Frequency,
        rotor_frequency: Frequency,
    ) -> AngularVelocity {
        let mechanical_frequency = em_basic_equations::mechanical_frequency(
            stator_frequency,
            rotor_frequency,
            self.pole_pairs(),
        );
        return (std::f64::consts::TAU * mechanical_frequency).into();
    }
}

impl MachineExt for RotMachine {
    type AssemblyRef<'a>
        = &'a ComponentRot
    where
        Self: 'a;
    type ComponentMut<'a>
        = &'a mut ComponentRot
    where
        Self: 'a;

    fn stator(&self) -> Self::AssemblyRef<'_> {
        return &self.stator;
    }

    fn stator_mut(&mut self) -> Self::ComponentMut<'_> {
        return &mut self.stator;
    }

    fn rotor(&self) -> Self::AssemblyRef<'_> {
        return &self.rotor;
    }

    fn rotor_mut(&mut self) -> Self::ComponentMut<'_> {
        return &mut self.rotor;
    }

    /// Calculate the geometrical air gap (the actual "free" space between the
    /// two components)
    fn geometrical_air_gap(&self) -> Length {
        if self.has_outer_stator() {
            return self.stator().air_gap_radius() - self.rotor().air_gap_radius();
        } else {
            return self.rotor().air_gap_radius() - self.stator().air_gap_radius();
        }
    }

    /// Calculate the magnetic air gap radius, i.e. the distance between the
    /// stator and the rotor core.
    fn core_air_gap(&self) -> Length {
        return (self.stator().core_rot().air_gap_radius()
            - self.rotor().core_rot().air_gap_radius())
        .abs();
    }

    /// Calculate the magnetically effective air gap (with consideration of the
    /// Carter factor).
    fn effective_air_gap(&self) -> Length {
        return self.core_air_gap() * self.carter_factor();
    }

    fn name(&self) -> &str {
        return &self.name;
    }

    fn lin_or_rot_velocity(
        &self,
        stator_frequency: Frequency,
        rotor_frequency: Frequency,
    ) -> LinearOrAngularVelocity {
        return self
            .angular_velocity(stator_frequency, rotor_frequency)
            .into();
    }

    fn lin_or_rot(&self) -> LinOrRot {
        return LinOrRot::Rot;
    }
}

#[cfg(feature = "serde")]
mod serde_impl {
    use super::*;

    #[cfg_attr(feature = "serde", derive(Deserialize))]
    pub(super) struct RotMachineSerde {
        name: String,
        stator: ComponentRot,
        rotor: ComponentRot,
    }

    impl TryFrom<RotMachineSerde> for RotMachine {
        type Error = stem_primitives::Error;

        fn try_from(value: RotMachineSerde) -> Result<Self, Self::Error> {
            return Self::new(value.name, value.stator, value.rotor);
        }
    }
}
