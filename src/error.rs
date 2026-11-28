use compare_variables::Comparison;
use stem_winding::stem_core::core::AssemblyFailure;
use stem_winding::stem_material::si::Length;

#[derive(Debug)]
pub enum Error {
    /// A given physical [`Length`] is not within its allowed value range.
    InvalidLength(Comparison<Length>),
    /// A given [`u16`] is not within its allowed value range.
    InvalidU16(Comparison<u16>),
    AssemblyFailure(AssemblyFailure),
    CoreNotWindable,
    TwoInnerAssemblies,
    TwoOuterAssemblies,
    StatorHasNoWinding,
    StatorSegmentedRotorSkewed,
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
        Error::AssemblyFailure(value)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for Error {}
