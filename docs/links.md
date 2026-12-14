stem_machine
============

<!-- This file has ben generated with build.rs by concatenating docs/links.md,
docs/main.md and (if available docs/end.md). Do not modify this file, instead
modify the components. -->

[`prelude`]: https://docs.rs/stem_machine/{{VERSION}}/stem_machine/prelude/
[`RotMachine`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/machine/struct.RotMachine.html
[`LinMachine`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/machine/struct.LinMachine.html
[`RotAssembly`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/assembly/struct.RotAssembly.html
[`LinAssembly`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/assembly/struct.LinAssembly.html
[`Sleeve`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/assembly/struct.Sleeve.html
[`MachineExt`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/machine/trait.MachineExt.html
[`AssemblyExt`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/assembly/trait.AssemblyExt.html
[`stator`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/machine/trait.MachineExt.html#tymethod.stator
[`rotor`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/machine/trait.MachineExt.html#tymethod.rotor
[`geometric_air_gap`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/machine/trait.MachineExt.html#tymethod.geometric_air_gap
[`core_air_gap`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/machine/trait.MachineExt.html#method.core_air_gap
[`effective_air_gap`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/machine/trait.MachineExt.html#method.effective_air_gap
[`AssemblyConfig`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/assembly/struct.AssemblyConfig.html
[`Machine`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/machine/enum.Machine.html
[`MachineRef`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/machine/enum.MachineRef.html
[`MachineRefMut`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/machine/enum.MachineRefMut.html
[`Assembly`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/assembly/enum.Assembly.html
[`AssemblyRef`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/assembly/enum.AssemblyRef.html
[`AssemblyRefMut`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/assembly/enum.AssemblyRefMut.html
[`slot_leakage_inductance`]:
https://docs.rs/stem_machine/{{VERSION}}/stem_machine/assembly/trait.AssemblyExt.html#tymethod.slot_leakage_inductance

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

The full API documentation is available at <https://docs.rs/stem_machine/{{VERSION}}/stem_machine>.

