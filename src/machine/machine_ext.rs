use std::{f64::INFINITY, num::NonZeroU16};

use compare_variables::Comparison;
use num::Complex;
use stem_core::planar_geo::prelude::*;
use stem_winding::prelude::*;

use crate::{
    assembly::{AssemblyExt, AssemblyRef},
    private::Sealed,
};

pub trait MachineExt: Sync + Send + 'static + Sealed {
    /// Returns the name of the motor
    fn name(&self) -> &str;

    fn stator(&self) -> AssemblyRef<'_>;

    fn rotor(&self) -> AssemblyRef<'_>;

    // /**
    // Calculate the linear or or angular velocity of the motor (depending on
    // whether it is a linear or a rotary motor) from the electrical stator and
    // rotor frequencies.  */
    // fn lin_or_rot_velocity(
    //     &self,
    //     stator_frequency: Frequency,
    //     rotor_frequency: Frequency,
    // ) -> LinearOrAngularVelocity;

    /// Calculate the geometrical air gap (the actual "free" space between the
    /// two components)
    fn geometrical_air_gap(&self) -> Length;

    /**
    This factor converts a rotor current with the specified `ordinal` to an equivalent stator current
    which creates the same magnetic field by applying it

    The formula is taken from [Hut18], slide 27.2e.
     */
    fn rotor_to_stator_current_conversion_factor(&self, spatial_order: SpatialOrder) -> f64;

    /**
    This factor converts a rotor voltage drop in the rotor winding with the specified `ordinal`
    to an equivalent stator voltage drop.

    The formula is taken from [Hut18], slide 27.2e.
     */
    fn rotor_to_stator_voltage_conversion_factor(&self, spatial_order: SpatialOrder) -> f64;

    // ===================================================================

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
        self.rotor().surface_magnet().is_some()
            || self.rotor().core().flux_barrier().is_some()
            || self.rotor().winding().is_none()
    }

    /// Returns the resulting skew angle of both components. If both components
    /// are skewed by the same angle, the resulting angle is zero, since the
    /// coils / magnets of both stator are aligned along the axial length.
    fn skew_angle(&self) -> f64 {
        let skew_angle_stator = match self.stator().core() {
            magnetic_core::CoreRef::Lin(c) => c.skew_angle(),
            magnetic_core::CoreRef::Rot(c) => c.skew_angle(),
        };
        let skew_angle_rotor = match self.rotor().core() {
            magnetic_core::CoreRef::Lin(c) => c.skew_angle(),
            magnetic_core::CoreRef::Rot(c) => c.skew_angle(),
        };
        return skew_angle_stator - skew_angle_rotor;
    }

    /// Returns the skew factor describing the linkage between stator and rotor
    fn skew_factor(&self, ordinal: usize) -> f64 {
        let num_segments_stator = match self.stator().core() {
            magnetic_core::CoreRef::Lin(c) => c.num_segments(),
            magnetic_core::CoreRef::Rot(c) => c.num_segments(),
        };
        let num_segments_rotor = match self.rotor().core() {
            magnetic_core::CoreRef::Lin(c) => c.num_segments(),
            magnetic_core::CoreRef::Rot(c) => c.num_segments(),
        };
        return magnetic_core::skew_factor(
            ordinal,
            self.skew_angle(),
            num_segments_stator + num_segments_rotor, // One of those is zero by definition.
        );
    }

    fn convert_rotor_to_stator_impedance(&self) -> f64 {
        return self.convert_rotor_to_stator_voltage(1.0)
            / self.convert_rotor_to_stator_current(1.0);
    }

    fn check_symmetry(&self) -> stem_primitives::Result<()> {
        if let Err(err) = self.stator().check_symmetry() {
            // Retrieve the symmetry error
            let element = match err.cause() {
                stem_primitives::ErrorType::Unsymmetric(stem_primitives::Unsymmetric {
                    component: _,
                    element,
                }) => element,
                _ => unreachable!(),
            };

            return Err(
                stem_primitives::ErrorType::Unsymmetric(stem_primitives::Unsymmetric {
                    component: Some(stem_primitives::Component::Stator),
                    element: *element,
                })
                .into(),
            );
        }

        if let Err(err) = self.rotor().check_symmetry() {
            // Retrieve the symmetry error
            let element = match err.cause() {
                stem_primitives::ErrorType::Unsymmetric(stem_primitives::Unsymmetric {
                    component: _,
                    element,
                }) => element,
                _ => unreachable!(),
            };

            return Err(
                stem_primitives::ErrorType::Unsymmetric(stem_primitives::Unsymmetric {
                    component: Some(stem_primitives::Component::Rotor),
                    element: *element,
                })
                .into(),
            );
        }

        return Ok(());
    }

    fn carter_factor(&self) -> f64 {
        return self.stator().carter_factor() * self.rotor().carter_factor();
    }

    /// Return the conversion factor between rotor and stator current. This
    /// factor can be calculated by eq. (3.56) in [Mat19]
    fn convert_stator_main_to_coupling_inductance(&self) -> f64 {
        let binding = self.stator();
        let stator_winding = match binding.winding() {
            Some(winding) => winding,
            None => return 0.0,
        };
        let binding = self.rotor();
        let rotor_winding = match binding.winding() {
            Some(winding) => winding,
            None => return 0.0,
        };

        let series_turns_per_phase = stator_winding.series_turns_per_phase(1);
        let tpf_stator =
            *series_turns_per_phase.numer() as f64 / *series_turns_per_phase.denom() as f64;

        let series_turns_per_phase = rotor_winding.series_turns_per_phase(1);
        let tpf_rotor =
            *series_turns_per_phase.numer() as f64 / *series_turns_per_phase.denom() as f64;

        return (2.0
            * self.skew_factor(self.stator().pole_pairs() as usize)
            * tpf_rotor
            * self.rotor().winding_factor(1, 1.0))
            / (stator_winding.phases() as f64 * tpf_stator * self.stator().winding_factor(1, 1.0));
    }

    fn shapes(
        &self,
        zone_config: &winding::ZoneDrawablesConfig,
        split_magnets: bool,
    ) -> Vec<Shape> {
        let (mut stator_shapes, mut rotor_shapes) = rayon::join(
            || self.stator().shapes(zone_config, split_magnets),
            || self.rotor().shapes(zone_config, split_magnets),
        );
        stator_shapes.append(&mut rotor_shapes);
        return stator_shapes;
    }

    #[cfg(feature = "cairo")]
    fn drawables(
        &self,
        zone_config: &winding::ZoneDrawablesConfig,
        split_magnets: bool,
    ) -> Vec<visualization::DrawableShape> {
        let (mut stator_drawables, mut rotor_drawables) = rayon::join(
            || self.stator().drawables(zone_config, split_magnets),
            || self.rotor().drawables(zone_config, split_magnets),
        );
        stator_drawables.append(&mut rotor_drawables);
        return stator_drawables;
    }
}
