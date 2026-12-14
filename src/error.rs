//! This module contains the [`Error`] enum, which represents the different
//! ways in which building or modifying an assembly or machine can fail.

use compare_variables::Comparison;
use stem_winding::stem_core::core::AssemblyFailure;
use stem_winding::stem_material::si::Length;

/// An enum representing errors resulting from attempting to build or modify an
/// assembly or a machine.
#[derive(Debug)]
pub enum Error {
    /// A given physical [`Length`] is not within its allowed value range.
    InvalidLength(Comparison<Length>),
    /// A given [`u16`] is not within its allowed value range.
    InvalidU16(Comparison<u16>),
    /// Wrapper around an [`AssemblyFailure`], which indicates a collision when
    /// building an assembly.
    AssemblyFailure(Box<AssemblyFailure>),
    /// A winding was passed together with a core which is not
    /// [windable](stem_winding::stem_core::core::CoreExt::is_windable).
    CoreNotWindable,
    /// Two inner assemblies were passed to
    /// [`RotMachine::new`](crate::machine::RotMachine). See its
    /// documentation for details.
    TwoInnerAssemblies,
    /// Two outer assemblies were passed to
    /// [`RotMachine::new`](crate::machine::RotMachine). See its
    /// documentation for details.
    TwoOuterAssemblies,
    /// When building a machine, a segmented stator was passed together with a
    /// continuously skewed rotor.
    StatorSegmentedRotorSkewed,
    /// When building a machine, a segmented rotor was passed together with a
    /// continuously skewed stator.
    RotorSegmentedStatorSkewed,
}

impl From<Comparison<Length>> for Error {
    fn from(value: Comparison<Length>) -> Self {
        Error::InvalidLength(value)
    }
}

impl From<Comparison<u16>> for Error {
    fn from(value: Comparison<u16>) -> Self {
        Error::InvalidU16(value)
    }
}

impl From<AssemblyFailure> for Error {
    fn from(value: AssemblyFailure) -> Self {
        Error::AssemblyFailure(Box::new(value))
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidLength(comparison) => comparison.fmt(f),
            Error::InvalidU16(comparison) => comparison.fmt(f),
            Error::AssemblyFailure(assembly_failure) => {
                write!(f, "assembly check failed: {assembly_failure:?}")
            }
            Error::CoreNotWindable => {
                write!(
                    f,
                    "a winding was given together with a core which is not windable"
                )
            }
            Error::TwoInnerAssemblies => write!(
                f,
                "two inner assemblies were given, but exactly one outer assembly is required"
            ),
            Error::TwoOuterAssemblies => write!(
                f,
                "two outer assemblies were given, but exactly one inner assembly is required"
            ),
            Error::StatorSegmentedRotorSkewed => write!(
                f,
                "a segmented stator cannot be combined with a continuously skewed rotor"
            ),
            Error::RotorSegmentedStatorSkewed => write!(
                f,
                "a segmented rotor cannot be combined with a continuously skewed stator"
            ),
        }
    }
}

impl std::error::Error for Error {}
