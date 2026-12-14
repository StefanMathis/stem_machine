stem_machine
============

<!-- This file has ben generated with build.rs by concatenating docs/links.md,
docs/main.md and (if available docs/end.md). Do not modify this file, instead
modify the components. -->

[`prelude`]: https://docs.rs/stem_machine/0.1.0/stem_machine/prelude/
[`RotMachine`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/machine/struct.RotMachine.html
[`LinMachine`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/machine/struct.LinMachine.html
[`RotAssembly`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/assembly/struct.RotAssembly.html
[`LinAssembly`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/assembly/struct.LinAssembly.html
[`Sleeve`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/assembly/struct.Sleeve.html
[`MachineExt`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/machine/trait.MachineExt.html
[`AssemblyExt`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/assembly/trait.AssemblyExt.html
[`stator`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/machine/trait.MachineExt.html#tymethod.stator
[`rotor`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/machine/trait.MachineExt.html#tymethod.rotor
[`geometric_air_gap`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/machine/trait.MachineExt.html#tymethod.geometric_air_gap
[`core_air_gap`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/machine/trait.MachineExt.html#method.core_air_gap
[`effective_air_gap`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/machine/trait.MachineExt.html#method.effective_air_gap
[`AssemblyConfig`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/assembly/struct.AssemblyConfig.html
[`Machine`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/machine/enum.Machine.html
[`MachineRef`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/machine/enum.MachineRef.html
[`MachineRefMut`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/machine/enum.MachineRefMut.html
[`Assembly`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/assembly/enum.Assembly.html
[`AssemblyRef`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/assembly/enum.AssemblyRef.html
[`AssemblyRefMut`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/assembly/enum.AssemblyRefMut.html
[`slot_leakage_inductance`]:
https://docs.rs/stem_machine/0.1.0/stem_machine/assembly/trait.AssemblyExt.html#tymethod.slot_leakage_inductance

[rot_machine.svg]: https://raw.githubusercontent.com/StefanMathis/stem_machine/refs/heads/main/docs/img/rot_machine.svg
[lin_machine.svg]:
https://github.com/StefanMathis/stem_machine/raw/main/docs/img/lin_machine.svg
[air_gap.svg]:
https://github.com/StefanMathis/stem_machine/raw/main/docs/img/air_gap.svg

[![Documentation](https://docs.rs/stem_machine/badge.svg)](https://docs.rs/stem_machine)
[![CI](https://github.com/StefanMathis/stem_machine/actions/workflows/ci.yml/badge.svg)](https://github.com/StefanMathis/stem_machine/actions/workflows/ci.yml)

Types and traits for defining electric machines in stem – a Simulation Toolbox
for Electric Machines. The [stem book] provides a comprehensive guide to the
framework, while this crate's documentation describes its API.

The full API documentation is available at <https://docs.rs/stem_machine/0.1.0/stem_machine>.

[serialization and deserialization]:
https://stefanmathis.github.io/stem_book/serialization_and_deserialization.html
[stem book]: https://stefanmathis.github.io/stem_book/
[serde_yaml]: https://crates.io/crates/serde_yaml
[serde_mosaic]: https://crates.io/crates/serde_mosaic
[serde_mosaic.rs]:
https://github.com/StefanMathis/stem_machine/blob/main/examples/serde_mosaic.rs
[MEAS-Servo.yaml]:
https://github.com/StefanMathis/stem_test_database/blob/main/src/RotMachine/MEAS-Servo.yaml
[Copper.yaml]:
https://github.com/StefanMathis/stem_test_database/blob/main/src/Material/Copper.yaml
[plot.rs]:
https://github.com/StefanMathis/stem_machine/blob/main/examples/plot.rs
[stem_core]: https://crates.io/crates/stem_core
[stem_magnet]: https://crates.io/crates/stem_magnet
[stem_material]: https://crates.io/crates/stem_material
[stem_slot]: https://crates.io/crates/stem_slot
[stem_winding]: https://crates.io/crates/stem_winding
[stem_wire]: https://crates.io/crates/stem_wire
[`RotCore`]:
https://docs.rs/stem_core/latest/stem_core/core/rot/struct.RotCore.html
[`LinCore`]:
https://docs.rs/stem_core/latest/stem_core/core/lin/struct.LinCore.html
[`Winding`]:
https://docs.rs/stem_winding/latest/stem_winding/winding/trait.Winding.html
[`Slot`]: https://docs.rs/stem_slot/latest/stem_slot/slot/trait.Slot.html
[`AirGap`]:
https://docs.rs/stem_core/latest/stem_core/air_gap/trait.AirGap.html
[`FluxBarrier`]:
https://docs.rs/stem_core/latest/stem_core/flux_barrier/trait.FluxBarrier.html
[`VarQuantity`]:
https://docs.rs/var_quantity/latest/var_quantity/struct.VarQuantity.html
[FLS-364 V1 example]:
https://github.com/StefanMathis/stem_machine/tree/main/examples/fls_364_v1

> **Feedback welcome!**\
> Found a bug, missing docs, or have a feature request?\
> Please open an issue on
> [GitHub](https://github.com/StefanMathis/stem_machine/issues).

![Cross section of the FLS-364 V1 motor with a distributed stator winding, a squirrel cage and interior permanent magnets][rot_machine.svg]

This crate provides a common interface for defining linear and rotary electrical
machines in stem. It combines the geometric, material and winding descriptions
of the individual machine components into a complete machine description.

These descriptions serve as input to simulation models in the stem framework.
Independently of any particular simulation model, this crate also allows
evaluating numerous machine properties, such as winding resistances, leakage
inductances, masses and moments of inertia. Calculating torque or force requires
an additional magnetic model.

# Reexports

`stem_machine` reexports the crates that describe the individual machine
components: [stem_core], [stem_magnet], [stem_material], [stem_slot],
[stem_winding] and [stem_wire]. You can therefore define a complete machine
with `stem_machine` as your only direct stem dependency. Its [`prelude`]
combines the machine and assembly types and traits with the preludes of the
component crates, so a single `use stem_machine::prelude::*;` suffices. Note
however that some very specific functionality of the subcrates is not part of
the prelude; for this case, they can be accessed via e.g.
`use stem_machine::stem_slot::special_item_here;`

# Example

The motor shown above is based on the FLS-364 V1 described in [\[1\]](#1).
It has a 36-slot, four-pole distributed stator winding. Its rotor combines a
squirrel cage with interior permanent magnets.

The file `assemblies.rs` in the [FLS-364 V1 example] defines the geometry,
materials and windings of both assemblies. Run `cargo run --example fls_364_v1`
from the crate directory to evaluate the motor properties.

Many properties of the machine are returned as [`VarQuantity`]s which represent
a physical quantity that may depend on operating conditions. In this example,
we pass the winding temperature to `eval` to obtain the stator phase resistance
at 20 °C and 120 °C.

```rust
use std::num::NonZeroU16;
use approxim::assert_abs_diff_eq;
use stem_machine::prelude::*;

// Definition of the stator and rotor assemblies - factored out of this example for brevity.
#[path = "../examples/fls_364_v1/assemblies.rs"]
mod assemblies;

let (stator, rotor) = assemblies::build();
let motor = RotMachine::new("FLS-364 V1".into(), stator, rotor)
    .expect("compatible assemblies");

// The stator and rotor radii determine the geometric air gap. Slotting on
// both sides of the air gap increases the magnetically effective air gap.
let gap = motor.geometric_air_gap();
assert_abs_diff_eq!(gap.get::<millimeter>(), 0.6, epsilon = 1e-12);
assert!(motor.effective_air_gap() > gap);

// Evaluate the resistance of the first stator phase at two temperatures
// using the temperature dependence of the conductor's resistivity.
let phase = NonZeroU16::new(1).expect("not zero");
let stator = motor.stator();
let resistance = stator.resistance(phase);

let cold = ThermodynamicTemperature::new::<degree_celsius>(20.0);
let r_cold = resistance.eval(&[cold.into()]).get::<ohm>();
assert_abs_diff_eq!(r_cold, 1.0157, epsilon = 1e-4);

let hot = ThermodynamicTemperature::new::<degree_celsius>(120.0);
let r_hot = resistance.eval(&[hot.into()]).get::<ohm>();
assert_abs_diff_eq!(r_hot, 1.4148, epsilon = 1e-4);

// The stator uses the effective air gap determined during construction.
// The phase leakage inductance includes the contributions from the slots,
// end windings and air gap.
let leakage = stator.leakage_inductance(phase).eval(&[]);
assert_abs_diff_eq!(leakage.get::<millihenry>(), 7.555, epsilon = 1e-3);

// Each rotor slot holds one cage bar. Each of the four poles contains
// two permanent magnets arranged in a V.
let rotor = motor.rotor();
let cage = rotor.winding().expect("the rotor has a squirrel cage");
assert_eq!(cage.slots().get(), 28);

let magnet_mass = rotor.interior_magnets_mass().eval(&[]);
assert_abs_diff_eq!(magnet_mass.get::<kilogram>(), 1.3068, epsilon = 1e-12);

// The mass includes both assemblies. Only the rotor contributes to the
// moment of inertia about the axis of rotation.
let mass = motor.mass().eval(&[]);
let inertia = motor.inertia().eval(&[]);
assert_abs_diff_eq!(mass.get::<kilogram>(), 25.599, epsilon = 1e-3);
assert_abs_diff_eq!(
    inertia.get::<kilogram_square_meter>(), 0.017106, epsilon = 1e-6
);
```

# Defining electrical machines

As shown in the previous example, a [`RotMachine`] is composed of two
[`RotAssembly`]s separated by an air gap. One acts as the stator, the other
as the rotor. Similarly, a [`LinMachine`] is composed of two [`LinAssembly`]s.
For the sake of consistency, the moving part of a linear machine is called a
rotor as well.

The following image shows a linear machine with a 12-slot, 10-pole
double-layer tooth-coil winding in the stator and surface-mounted permanent
magnets on the rotor. Both stator and rotor are covered by a [`Sleeve`] on
the side facing the air gap:

![Linear machine with a tooth-coil winding and surface magnets][lin_machine.svg]

## Stator and rotor assemblies

The centerpiece of each assembly is a magnetic core ([`RotCore`] or
[`LinCore`]) as defined in [stem_core]. The slots and flux barriers, if
present, are part of the core. When building the assembly, we can optionally
add a winding, a surface magnet assembly and a sleeve.

The following example shows how to build the linear motor depicted above.
For simplicity's sake, it uses `Material::default()` throughout.

```rust
use std::sync::Arc;
use stem_machine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mm = Length::new::<millimeter>;
    let material = Arc::new(Material::default());
    let sleeve = SleeveParams::new(material.clone(), mm(2.0))?;

    // Stator: A double-layer tooth-coil winding in 12 rectangular slots.
    let winding = ToothCoilWinding::new(ToothCoilMinimalBuilder {
        slots: 12.try_into()?,
        pole_pairs: 5.try_into()?,
        phases: 3.try_into()?,
        layers: 2.try_into()?,
        winding_table_constructor: WindingTableConstructor::Tingley,
    })?;
    let slot = RectangularSlot::new(mm(10.0), mm(2.0), mm(12.0), mm(1.0), true)?;
    let mut builder = LinCoreBuilder {
        width: mm(200.0),
        height: mm(20.0),
        axial_length: mm(165.0),
        axial_coil_overhang: mm(6.0),
        skew_angle: 0.0,
        iron_fill_factor: 0.95,
        material: material.clone(),
        pole_pairs: winding.pole_pairs(),
        air_gap: Box::new(SlottedAirGap::new(
            winding.slots(),
            true,
            CarterFactorModel::Bin12,
            Arc::new(slot),
        )),
        flux_barrier: None,
    };
    let stator_core = LinCore::new(builder.clone())?;
    let stator = LinAssembly::new(
        stator_core,
        Some(Arc::new(winding)),
        None, // No surface magnets
        Some(sleeve.clone()),
    )?;

    // Rotor: Two block magnets per pole on a smooth core surface.
    builder.height = mm(10.0);
    builder.axial_coil_overhang = mm(0.0);
    builder.air_gap = Box::new(PlainAirGap::with_num_segments(0));
    let rotor_core = LinCore::new(builder)?;
    let magnet = BlockMagnet::new(mm(20.0), mm(8.0), mm(5.0), mm(0.0), material)?;
    let magnets = MagnetAssembly::new(magnet, 1.try_into()?, 2.try_into()?);
    let rotor = LinAssembly::new(
        rotor_core,
        None, // No winding
        Some(magnets),
        Some(sleeve),
    )?;

    // Leave a gap of 2 mm between the two sleeves.
    let motor = LinMachine::new("Linear motor".into(), stator, rotor, mm(2.0))?;
    assert_eq!(motor.stator().slots(), 12);
    assert_eq!(motor.rotor().num_surface_magnets(), 20);
    assert!((motor.core_air_gap().get::<millimeter>() - 11.0).abs() < 1e-12);
    Ok(())
}
```

## Construction-time checks

When building an assembly, the individual components are checked for
collisions. If a winding is present, the number of pole pairs of the winding
and the core must be identical. For a slotted core, the number of slots must
match as well.

When combining the two assemblies into a machine, the number of pole pairs
of stator and rotor must again be identical. The number of slots, however,
may differ. The FLS-364 V1, for example, has 36 stator slots and 28 rotor
slots, but both assemblies have two pole pairs.

For a rotary machine, the radii of the two assemblies determine the width
of the air gap. For a linear machine, we specify the width of the air gap
when calling `LinMachine::new` as shown in the example of the previous section.
In both cases, the geometric air gap must be larger than zero.

# Machine and assembly properties

Most of the methods used in the previous examples are provided by two
extension traits: [`MachineExt`] for properties common to linear and rotary
machines and [`AssemblyExt`] for those common to linear and rotary assemblies.
For example, `motor.mass()` returns the mass of the entire machine, whereas
`motor.stator().mass()` and `motor.rotor().mass()` return the masses of the
individual assemblies. The [`stator`] and [`rotor`] methods are provided by
[`MachineExt`].

## Air gap

In the previous example, we specified an air gap of 2 mm when building the
linear motor. Why then does `motor.core_air_gap()` return 11 mm?

![Geometric, core and effective air gap][air_gap.svg]

Depending on the application, we distinguish between three air gap widths:

- [`geometric_air_gap`]: The clearance between stator and rotor, i.e. the
  distance of 2 mm between the two sleeves in our example.
- [`core_air_gap`]: The distance between the magnetic cores. In our example,
  we have to add the thickness of both sleeves (2 mm each) and the thickness
  of the surface magnets (5 mm) to the geometric air gap.
- [`effective_air_gap`]: The magnetically effective air gap. Slotting reduces
  the magnetic permeance of the air gap. To account for this effect, the
  core air gap is multiplied by the Carter factors of stator and rotor.

When combining two assemblies into a machine, the core and effective air gaps
are calculated and stored in both assemblies. For a stand-alone assembly,
both values default to infinity and can be specified via [`AssemblyConfig`].

## Working with linear and rotary machines

If the machine type is only known at runtime, e.g. when reading a machine
from a file, we can use the [`Machine`] enum which wraps either a [`LinMachine`]
or a [`RotMachine`]. The same applies to assemblies. In addition to the owning
enums, this crate provides borrowing variants:

|                       | Machine            | Assembly            |
|-----------------------|--------------------|---------------------|
| Owned                 | [`Machine`]        | [`Assembly`]        |
| Shared reference      | [`MachineRef`]     | [`AssemblyRef`]     |
| Mutable reference     | [`MachineRefMut`]  | [`AssemblyRefMut`]  |

All three machine enums implement [`MachineExt`] and all three assembly enums
implement [`AssemblyExt`]. Consequently, we can calculate e.g. the slot
leakage inductance of the stator winding without having to distinguish
between a linear and a rotary machine:

```rust
use std::num::NonZeroU16;
use stem_machine::prelude::*;

#[path = "../examples/fls_364_v1/assemblies.rs"]
mod assemblies;

let (stator, rotor) = assemblies::build();
let motor = RotMachine::new("FLS-364 V1".into(), stator, rotor)
    .expect("compatible assemblies");
let machine: Machine = motor.into();

let stator: AssemblyRef<'_> = machine.stator();
let phase = NonZeroU16::new(1).expect("not zero");
let leakage = stator.slot_leakage_inductance(phase);

// For comparison, calculate the same quantity directly via the winding.
let winding = stator.winding().expect("the stator has a winding");
let from_winding = winding.slot_leakage_inductance(
    stator.core(), phase, machine.effective_air_gap()
);
assert_eq!(leakage.eval(&[]), from_winding.eval(&[]));
```

Note that when calling [`slot_leakage_inductance`] on the stator, we only
have to specify the phase. The stator passes its core and the effective air
gap to the [`Winding`] method for us. If the assembly has no winding, the
assembly method returns 0 H.

# Serialization and deserialization

If the `serde` feature is enabled, machines and assemblies can be serialized
and deserialized. Deserialization performs the same checks as the constructors.

The following example uses [serde_yaml] to deserialize a [`LinMachine`].
For simplicity, we omit the windings and magnets and use two identical
assemblies. The YAML anchor `&assembly` allows us to reuse the definition of
the stator for the rotor via `*assembly`.

```rust
# #[cfg(feature = "serde")]
# {
use stem_machine::prelude::*;

let yaml = "
name: Linear machine
geometric_air_gap: 2 mm
stator: &assembly
    core:
        width: 200 mm
        height: 20 mm
        axial_length: 165 mm
        skew_angle: 0
        iron_fill_factor: 0.95
        material:
            name: Electrical steel
            relative_permeability: 6000
        pole_pairs: 5
        air_gap:
            PlainAirGap: {}
    sleeve:
        thickness: 2 mm
        material:
            name: Titanium
            mass_density: 4500 kg/m^3
rotor: *assembly
";

let machine: LinMachine = serde_yaml::from_str(yaml).expect("valid machine");

// The distance between the cores includes the thickness of both sleeves.
assert_eq!(machine.geometric_air_gap().get::<millimeter>(), 2.0);
assert_eq!(machine.core_air_gap().get::<millimeter>(), 6.0);

// Serialize the machine and read it back.
let serialized = serde_yaml::to_string(&machine).expect("valid YAML");
let restored: LinMachine = serde_yaml::from_str(&serialized).expect("valid machine");
assert_eq!(restored.core_air_gap(), machine.core_air_gap());

// As with LinMachine::new, the geometric air gap must be positive.
let invalid = yaml.replace("geometric_air_gap: 2 mm", "geometric_air_gap: 0 mm");
assert!(serde_yaml::from_str::<LinMachine>(&invalid).is_err());
# }
```

If several machines use the same materials, we can store the material
properties in separate files. A `material` field containing only a `name`
is interpreted as a reference and requires a [serde_mosaic] database manager
to resolve it. For example, [MEAS-Servo.yaml] specifies `Copper` as the
conductor material of the stator winding. The [serde_mosaic.rs] example
shows how to read this machine and evaluate the phase resistance using the
temperature dependence of the resistivity defined in [Copper.yaml].

See the chapter [serialization and deserialization] of the [stem book] for
details on the representation of physical quantities and their units.

# Visualization

If the `cairo` feature is enabled, the `drawables` method of [`AssemblyExt`]
returns an iterator over the drawable components of an assembly. Stator and
rotor share a coordinate system, so drawing both into the same viewport gives
us a cross section of the entire machine. The [plot.rs] example was used to
create the cross sections of the rotary and linear machines shown above.

# Caching

Some properties of an assembly, such as the masses of its individual
components, are calculated once during construction. This is independent of
the `caching` feature.

With the `caching` feature enabled, machines and assemblies can also reuse
results which depend on arguments supplied at runtime. For example, the
first call to `stator.main_inductance(phase, spatial_order)` stores the
result in a bounded cache. Subsequent calls with the same phase and spatial
order reuse this result as long as it remains in the cache.

By default, caching is enabled for assemblies with a winding. Calling
`enable_caching` on a machine enables or disables caching for both the
machine and its assemblies. Disabling caching discards the cached results.

# Literature

<a id="1">\[1\]</a>
Mathis, S.: Permanentmagneterregte Line-Start-Antriebe in Ferrittechnik,
PhD thesis, Shaker, 2019, URL:
<https://kluedo.ub.rptu.de/frontdoor/index/index/docId/8192>
