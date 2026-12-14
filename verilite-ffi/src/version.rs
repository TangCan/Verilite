//! IDL / ABI version negotiation (docs/ffi-session-idl.md §2).

/// Document version string for this crate's FFI surface.
pub const IDL_VERSION: &str = "0.1.0";

/// Incompatible changes bump major.
pub const ABI_MAJOR: u16 = 0;

/// Additive changes bump minor.
pub const ABI_MINOR: u16 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbiVersion {
    pub major: u16,
    pub minor: u16,
}

impl AbiVersion {
    pub const fn current() -> Self {
        Self {
            major: ABI_MAJOR,
            minor: ABI_MINOR,
        }
    }

    /// Host and library must share the same major; host may require `minor <=` its own.
    pub fn is_compatible_with(self, host: Self) -> bool {
        self.major == host.major && self.minor <= host.minor
    }
}
