#[cfg(feature = "caching")]
mod caching_tests {
    use std::{
        num::NonZeroU16,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
    };

    use stem_machine::prelude::*;

    #[cfg(feature = "serde")]
    use serde::{Deserialize, Serialize};

    #[derive(Clone)]
    #[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
    struct CacheCounterWinding(Arc<AtomicUsize>);

    // Required for serializing trait objects when the serde feature is enabled.
    #[cfg_attr(feature = "serde", typetag::serde)]
    impl Winding for CacheCounterWinding {
        fn phases(&self) -> NonZeroU16 {
            NonZeroU16::new(3).expect("not zero")
        }

        fn slots(&self) -> NonZeroU16 {
            NonZeroU16::new(12).expect("not zero")
        }

        fn pole_pairs(&self) -> NonZeroU16 {
            NonZeroU16::new(1).expect("not zero")
        }

        fn parallel_paths(&self, phase: NonZeroU16) -> NonZeroU16 {
            let _ = phase;
            NonZeroU16::new(1).expect("not zero")
        }

        fn connection(&self) -> Connection {
            Connection::Star
        }

        fn coil_layout(&self) -> CoilLayout {
            CoilLayout::Single
        }

        /// Returns the coil occupying the given [`Zone`], if any.
        fn coil_at(&self, zone: Zone) -> Option<&Coil> {
            let _ = zone;
            None
        }

        fn as_dyn(&self) -> &dyn Winding {
            self
        }

        fn resistance(
            &self,
            core: CoreRef<'_>,
            phase: NonZeroU16,
        ) -> VarQuantity<ElectricalResistance> {
            let _ = core;
            let _ = phase;
            self.0.fetch_add(1, Ordering::Relaxed);
            ElectricalResistance::new::<ohm>(1.0).into()
        }

        fn main_inductance(
            &self,
            core: CoreRef<'_>,
            phase: NonZeroU16,
            spatial_order: SpatialOrder,
            effective_air_gap: Length,
        ) -> VarQuantity<Inductance> {
            let _ = core;
            let _ = spatial_order;
            let _ = phase;
            self.0.fetch_add(1, Ordering::Relaxed);
            (Inductance::new::<henry>(1.0) * effective_air_gap.get::<meter>()).into()
        }

        fn air_gap_leakage_inductance(
            &self,
            core: CoreRef<'_>,
            phase: NonZeroU16,
            effective_air_gap: Length,
        ) -> VarQuantity<Inductance> {
            let _ = core;
            let _ = phase;
            self.0.fetch_add(1, Ordering::Relaxed);
            (Inductance::new::<henry>(1.0) * effective_air_gap.get::<meter>()).into()
        }

        fn end_winding_leakage_inductance(
            &self,
            core: CoreRef<'_>,
            phase: NonZeroU16,
            effective_air_gap: Length,
        ) -> VarQuantity<Inductance> {
            let _ = core;
            let _ = phase;
            self.0.fetch_add(1, Ordering::Relaxed);
            (Inductance::new::<henry>(1.0) * effective_air_gap.get::<meter>()).into()
        }

        fn slot_leakage_inductance(
            &self,
            core: CoreRef<'_>,
            phase: NonZeroU16,
            effective_air_gap: Length,
        ) -> VarQuantity<Inductance> {
            let _ = core;
            let _ = phase;
            self.0.fetch_add(1, Ordering::Relaxed);
            (Inductance::new::<henry>(1.0) * effective_air_gap.get::<meter>()).into()
        }

        fn is_symmetric(&self) -> bool {
            true
        }

        fn is_symmetric_in_core(&self, core: CoreRef<'_>) -> bool {
            let _ = core;
            true
        }

        fn winding_factor(&self, phase: NonZeroU16, spatial_order: SpatialOrder) -> f64 {
            let _ = phase;
            let _ = spatial_order;
            self.0.fetch_add(1, Ordering::Relaxed);
            1.0
        }
    }

    fn create_lin_assembly(counter: Arc<AtomicUsize>) -> Assembly {
        let stator_slot = RectangularSlot::new(
            Length::new::<millimeter>(10.0),
            Length::new::<millimeter>(2.0),
            Length::new::<millimeter>(12.0),
            Length::new::<millimeter>(1.0),
            true,
        )
        .expect("valid slot");

        let core = LinCore::new(LinCoreBuilder {
            axial_length: Length::new::<millimeter>(165.0),
            axial_coil_overhang: Length::new::<millimeter>(6.0),
            skew_angle: 0.0,
            iron_fill_factor: 0.95,
            material: Arc::new(Material::default()),
            pole_pairs: NonZeroU16::new(1).expect("not zero"),
            air_gap: Box::new(SlottedAirGap::new(
                NonZeroU16::new(12).expect("not zero"),
                false,
                CarterFactorModel::Bin12,
                Arc::new(stator_slot),
            )),
            flux_barrier: None,
            height: Length::new::<millimeter>(20.0),
            width: Length::new::<millimeter>(200.0),
        })
        .expect("valid core");

        return LinAssembly::new(
            core,
            Some(Arc::new(CacheCounterWinding(counter))),
            None,
            None,
        )
        .expect("valid assembly")
        .into();
    }

    fn create_rot_assembly(counter: Arc<AtomicUsize>) -> Assembly {
        let stator_slot = RectangularSlot::new(
            Length::new::<millimeter>(10.0),
            Length::new::<millimeter>(2.0),
            Length::new::<millimeter>(12.0),
            Length::new::<millimeter>(1.0),
            true,
        )
        .expect("valid slot");

        let core = RotCore::new(RotCoreBuilder {
            axial_length: Length::new::<millimeter>(165.0),
            axial_coil_overhang: Length::new::<millimeter>(6.0),
            skew_angle: 0.0,
            iron_fill_factor: 0.95,
            material: Arc::new(Material::default()),
            pole_pairs: NonZeroU16::new(1).expect("not zero"),
            air_gap: Box::new(SlottedAirGap::new(
                NonZeroU16::new(12).expect("not zero"),
                false,
                CarterFactorModel::Bin12,
                Arc::new(stator_slot),
            )),
            flux_barrier: None,
            air_gap_radius: Length::new::<millimeter>(50.0),
            yoke_radius: Length::new::<millimeter>(20.0),
        })
        .expect("valid core");

        return RotAssembly::new(
            core,
            Some(Arc::new(CacheCounterWinding(counter))),
            None,
            None,
        )
        .expect("valid assembly")
        .into();
    }

    #[test]
    fn test_resistance() {
        for create_assembly in [create_lin_assembly, create_rot_assembly] {
            // With caching
            {
                let counter = Arc::new(AtomicUsize::new(0));
                let mut assembly = create_assembly(counter.clone());

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly.enable_caching(true);

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly
                    .resistance(1.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 1);

                assembly
                    .resistance(1.try_into().expect("not zero"))
                    .eval(&[]);

                assembly
                    .resistance(2.try_into().expect("not zero"))
                    .eval(&[]);

                assembly
                    .resistance(3.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 3);

                assembly
                    .resistance(1.try_into().expect("not zero"))
                    .eval(&[]);

                assembly
                    .resistance(2.try_into().expect("not zero"))
                    .eval(&[]);

                assembly
                    .resistance(3.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 3);
            }

            // Without caching
            {
                let counter = Arc::new(AtomicUsize::new(0));
                let mut assembly = create_assembly(counter.clone());

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly.enable_caching(false);

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly
                    .resistance(1.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 1);

                assembly
                    .resistance(1.try_into().expect("not zero"))
                    .eval(&[]);

                assembly
                    .resistance(2.try_into().expect("not zero"))
                    .eval(&[]);

                assembly
                    .resistance(3.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 4);

                assembly
                    .resistance(1.try_into().expect("not zero"))
                    .eval(&[]);

                assembly
                    .resistance(2.try_into().expect("not zero"))
                    .eval(&[]);

                assembly
                    .resistance(3.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 7);
            }
        }
    }

    #[test]
    fn test_main_inductance() {
        for create_assembly in [create_lin_assembly, create_rot_assembly] {
            // With caching
            {
                let counter = Arc::new(AtomicUsize::new(0));
                let mut assembly = create_assembly(counter.clone());

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly.enable_caching(true);

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly
                    .main_inductance(1.try_into().expect("not zero"), SpatialOrder::Electrical(1))
                    .eval(&[]);

                assembly
                    .main_inductance(1.try_into().expect("not zero"), SpatialOrder::Electrical(1))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 1);

                assembly
                    .main_inductance(1.try_into().expect("not zero"), SpatialOrder::Electrical(2))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 2);

                assembly
                    .main_inductance(1.try_into().expect("not zero"), SpatialOrder::Electrical(2))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 2);

                assembly
                    .main_inductance(2.try_into().expect("not zero"), SpatialOrder::Electrical(1))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 3);

                assembly
                    .main_inductance(2.try_into().expect("not zero"), SpatialOrder::Electrical(2))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 4);
            }

            // Without caching
            {
                let counter = Arc::new(AtomicUsize::new(0));
                let mut assembly = create_assembly(counter.clone());

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly.enable_caching(false);

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly
                    .main_inductance(1.try_into().expect("not zero"), SpatialOrder::Electrical(1))
                    .eval(&[]);

                assembly
                    .main_inductance(1.try_into().expect("not zero"), SpatialOrder::Electrical(1))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 2);

                assembly
                    .main_inductance(1.try_into().expect("not zero"), SpatialOrder::Electrical(2))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 3);

                assembly
                    .main_inductance(1.try_into().expect("not zero"), SpatialOrder::Electrical(2))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 4);

                assembly
                    .main_inductance(2.try_into().expect("not zero"), SpatialOrder::Electrical(1))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 5);

                assembly
                    .main_inductance(2.try_into().expect("not zero"), SpatialOrder::Electrical(2))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 6);
            }
        }
    }

    #[test]
    fn test_inductance() {
        for create_assembly in [create_lin_assembly, create_rot_assembly] {
            // With caching
            {
                let counter = Arc::new(AtomicUsize::new(0));
                let mut assembly = create_assembly(counter.clone());

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly.enable_caching(true);

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly
                    .inductance(1.try_into().expect("not zero"))
                    .eval(&[]);

                assembly
                    .inductance(1.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 4);

                assembly
                    .inductance(1.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 4);

                assembly
                    .inductance(1.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 4);

                assembly
                    .inductance(2.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 8);

                assembly
                    .inductance(2.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 8);
            }

            // Without caching
            {
                let counter = Arc::new(AtomicUsize::new(0));
                let mut assembly = create_assembly(counter.clone());

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly.enable_caching(false);

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly
                    .inductance(1.try_into().expect("not zero"))
                    .eval(&[]);

                assembly
                    .inductance(1.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 8);

                assembly
                    .inductance(1.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 12);

                assembly
                    .inductance(2.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 16);

                assembly
                    .inductance(2.try_into().expect("not zero"))
                    .eval(&[]);

                assert_eq!(counter.load(Ordering::Relaxed), 20);
            }
        }
    }

    #[test]
    fn test_winding_factor() {
        for create_assembly in [create_lin_assembly, create_rot_assembly] {
            // With caching
            {
                let counter = Arc::new(AtomicUsize::new(0));
                let mut assembly = create_assembly(counter.clone());

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly.enable_caching(true);

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly
                    .winding_factor(1.try_into().expect("not zero"), SpatialOrder::Electrical(1));

                assert_eq!(counter.load(Ordering::Relaxed), 1);

                assembly
                    .winding_factor(1.try_into().expect("not zero"), SpatialOrder::Electrical(1));

                assert_eq!(counter.load(Ordering::Relaxed), 1);

                assembly
                    .winding_factor(1.try_into().expect("not zero"), SpatialOrder::Electrical(2));

                assert_eq!(counter.load(Ordering::Relaxed), 2);

                assembly
                    .winding_factor(1.try_into().expect("not zero"), SpatialOrder::Electrical(2));

                assert_eq!(counter.load(Ordering::Relaxed), 2);
            }

            // Without caching
            {
                let counter = Arc::new(AtomicUsize::new(0));
                let mut assembly = create_assembly(counter.clone());

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly.enable_caching(false);

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly
                    .winding_factor(1.try_into().expect("not zero"), SpatialOrder::Electrical(1));

                assert_eq!(counter.load(Ordering::Relaxed), 1);

                assembly
                    .winding_factor(1.try_into().expect("not zero"), SpatialOrder::Electrical(1));

                assert_eq!(counter.load(Ordering::Relaxed), 2);

                assembly
                    .winding_factor(1.try_into().expect("not zero"), SpatialOrder::Electrical(2));

                assert_eq!(counter.load(Ordering::Relaxed), 3);

                assembly
                    .winding_factor(1.try_into().expect("not zero"), SpatialOrder::Electrical(2));

                assert_eq!(counter.load(Ordering::Relaxed), 4);
            }
        }
    }

    #[test]
    fn test_flux_linkage_per_air_gap_flux_density() {
        for create_assembly in [create_lin_assembly, create_rot_assembly] {
            // With caching
            {
                let counter = Arc::new(AtomicUsize::new(0));
                let mut assembly = create_assembly(counter.clone());

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly.enable_caching(true);

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly.flux_linkage_per_air_gap_flux_density(
                    1.try_into().expect("not zero"),
                    SpatialOrder::Electrical(1),
                );

                assert_eq!(counter.load(Ordering::Relaxed), 1);

                assembly.flux_linkage_per_air_gap_flux_density(
                    1.try_into().expect("not zero"),
                    SpatialOrder::Electrical(1),
                );

                assert_eq!(counter.load(Ordering::Relaxed), 1);

                assembly.flux_linkage_per_air_gap_flux_density(
                    1.try_into().expect("not zero"),
                    SpatialOrder::Electrical(2),
                );

                assert_eq!(counter.load(Ordering::Relaxed), 2);

                assembly.flux_linkage_per_air_gap_flux_density(
                    1.try_into().expect("not zero"),
                    SpatialOrder::Electrical(2),
                );

                assert_eq!(counter.load(Ordering::Relaxed), 2);
            }

            // Without caching
            {
                let counter = Arc::new(AtomicUsize::new(0));
                let mut assembly = create_assembly(counter.clone());

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly.enable_caching(false);

                assert_eq!(counter.load(Ordering::Relaxed), 0);

                assembly.flux_linkage_per_air_gap_flux_density(
                    1.try_into().expect("not zero"),
                    SpatialOrder::Electrical(1),
                );

                assert_eq!(counter.load(Ordering::Relaxed), 1);

                assembly.flux_linkage_per_air_gap_flux_density(
                    1.try_into().expect("not zero"),
                    SpatialOrder::Electrical(1),
                );

                assert_eq!(counter.load(Ordering::Relaxed), 2);

                assembly.flux_linkage_per_air_gap_flux_density(
                    1.try_into().expect("not zero"),
                    SpatialOrder::Electrical(2),
                );

                assert_eq!(counter.load(Ordering::Relaxed), 3);

                assembly.flux_linkage_per_air_gap_flux_density(
                    1.try_into().expect("not zero"),
                    SpatialOrder::Electrical(2),
                );

                assert_eq!(counter.load(Ordering::Relaxed), 4);
            }
        }
    }

    #[test]
    fn test_set_core_air_gap() {
        for create_assembly in [create_lin_assembly, create_rot_assembly] {
            {
                let counter = Arc::new(AtomicUsize::new(0));
                let mut assembly = create_assembly(counter.clone());
                assembly.enable_caching(true);

                assert!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>()
                        .is_infinite()
                );

                assert_eq!(counter.load(Ordering::Relaxed), 4);

                assert!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>()
                        .is_infinite()
                );

                assert_eq!(counter.load(Ordering::Relaxed), 4);

                assembly
                    .set_core_air_gap(Length::new::<meter>(2.0))
                    .unwrap();

                assert!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>()
                        .is_infinite()
                );

                assert_eq!(counter.load(Ordering::Relaxed), 8);

                assert!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>()
                        .is_infinite()
                );

                assert_eq!(counter.load(Ordering::Relaxed), 8);
            }
            {
                let counter = Arc::new(AtomicUsize::new(0));
                let mut assembly = create_assembly(counter.clone());
                assembly.enable_caching(false);

                assert!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>()
                        .is_infinite()
                );

                assert_eq!(counter.load(Ordering::Relaxed), 4);

                assert!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>()
                        .is_infinite()
                );

                assert_eq!(counter.load(Ordering::Relaxed), 8);

                assembly
                    .set_core_air_gap(Length::new::<meter>(2.0))
                    .unwrap();

                assert!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>()
                        .is_infinite()
                );

                assert_eq!(counter.load(Ordering::Relaxed), 12);

                assert!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>()
                        .is_infinite()
                );

                assert_eq!(counter.load(Ordering::Relaxed), 16);
            }
        }
    }

    #[test]
    fn test_set_effective_air_gap() {
        for create_assembly in [create_lin_assembly, create_rot_assembly] {
            {
                let counter = Arc::new(AtomicUsize::new(0));
                let mut assembly = create_assembly(counter.clone());
                assembly.enable_caching(true);

                assert!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>()
                        .is_infinite()
                );

                assert_eq!(counter.load(Ordering::Relaxed), 4);

                assert!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>()
                        .is_infinite()
                );

                assert_eq!(counter.load(Ordering::Relaxed), 4);

                assembly
                    .set_effective_air_gap(Length::new::<meter>(2.0))
                    .unwrap();

                assert_eq!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>(),
                    8.0
                );

                assert_eq!(counter.load(Ordering::Relaxed), 8);

                assert_eq!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>(),
                    8.0
                );

                assert_eq!(counter.load(Ordering::Relaxed), 8);
            }
            {
                let counter = Arc::new(AtomicUsize::new(0));
                let mut assembly = create_assembly(counter.clone());
                assembly.enable_caching(false);

                assert!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>()
                        .is_infinite()
                );

                assert_eq!(counter.load(Ordering::Relaxed), 4);

                assert!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>()
                        .is_infinite()
                );

                assert_eq!(counter.load(Ordering::Relaxed), 8);

                assembly
                    .set_effective_air_gap(Length::new::<meter>(2.0))
                    .unwrap();

                assert_eq!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>(),
                    8.0
                );

                assert_eq!(counter.load(Ordering::Relaxed), 12);

                assert_eq!(
                    assembly
                        .inductance(1.try_into().expect("not zero"))
                        .eval(&[])
                        .get::<henry>(),
                    8.0
                );
                assert_eq!(counter.load(Ordering::Relaxed), 16);
            }
        }
    }
}
