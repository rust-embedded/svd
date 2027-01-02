use super::CaseSensitivity;

/// Specify the security privilege to access an address region
///
/// This information is relevant for the programmer as well as the debugger
/// when no universal access permissions have been granted.
/// If no specific information is provided, an address region is accessible in any mode
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protection {
    /// Secure permission required for access
    #[cfg_attr(feature = "serde", serde(rename = "s"))]
    Secure,

    /// Non-secure or secure permission required for access
    #[cfg_attr(feature = "serde", serde(rename = "n"))]
    NonSecure,

    /// Privileged permission required for access
    #[cfg_attr(feature = "serde", serde(rename = "p"))]
    Privileged,
}

impl Default for Protection {
    fn default() -> Self {
        Self::NonSecure
    }
}

impl Protection {
    /// Parse a string into an [`Protection`] value, returning [`Option::None`] if the string is not valid.
    pub fn parse_str(s: &str) -> Option<Self> {
        Self::parse_str_with_case(s, CaseSensitivity::Sensitive)
    }

    /// Like [`Protection::parse_str`], but with configurable [`CaseSensitivity`].
    pub fn parse_str_with_case(s: &str, case: CaseSensitivity) -> Option<Self> {
        [Self::Secure, Self::NonSecure, Self::Privileged]
            .into_iter()
            .find(|protection| case.eq(protection.as_str(), s))
    }

    /// Convert this [`Protection`] into a static string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Secure => "s",
            Self::NonSecure => "n",
            Self::Privileged => "p",
        }
    }
}
