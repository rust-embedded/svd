use super::CaseSensitivity;

/// Register data type
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "snake_case")
)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataType {
    /// unsigned byte
    U8,
    /// unsigned half word
    U16,
    /// unsigned word
    U32,
    /// unsigned double word
    U64,
    /// signed byte
    I8,
    /// signed half word
    I16,
    /// signed world
    I32,
    /// signed double word
    I64,
    /// pointer to unsigned byte
    U8Ptr,
    /// pointer to unsigned half word
    U16Ptr,
    /// pointer to unsigned word
    U32Ptr,
    /// pointer to unsigned double word
    U64Ptr,
    /// pointer to signed byte
    I8Ptr,
    /// pointer to signed half word
    I16Ptr,
    /// pointer to signed world
    I32Ptr,
    /// pointer to signed double word
    I64Ptr,
}

impl DataType {
    /// Parse a string into an [`DataType`] value, returning [`Option::None`] if the string is not valid.
    pub fn parse_str(s: &str) -> Option<Self> {
        Self::parse_str_with_case(s, CaseSensitivity::Sensitive)
    }

    /// Like [`DataType::parse_str`], but with configurable [`CaseSensitivity`].
    pub fn parse_str_with_case(s: &str, case: CaseSensitivity) -> Option<Self> {
        [
            Self::U8,
            Self::U16,
            Self::U32,
            Self::U64,
            Self::I8,
            Self::I16,
            Self::I32,
            Self::I64,
            Self::U8Ptr,
            Self::U16Ptr,
            Self::U32Ptr,
            Self::U64Ptr,
            Self::I8Ptr,
            Self::I16Ptr,
            Self::I32Ptr,
            Self::I64Ptr,
        ]
        .into_iter()
        .find(|data_type| case.eq(data_type.as_str(), s))
    }

    /// Convert this [`DataType`] into a static string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::U8 => "uint8_t",
            Self::U16 => "uint16_t",
            Self::U32 => "uint32_t",
            Self::U64 => "uint64_t",
            Self::I8 => "int8_t",
            Self::I16 => "int16_t",
            Self::I32 => "int32_t",
            Self::I64 => "int64_t",
            Self::U8Ptr => "uint8_t *",
            Self::U16Ptr => "uint16_t *",
            Self::U32Ptr => "uint32_t *",
            Self::U64Ptr => "uint64_t *",
            Self::I8Ptr => "int8_t *",
            Self::I16Ptr => "int16_t *",
            Self::I32Ptr => "int32_t *",
            Self::I64Ptr => "int64_t *",
        }
    }
}
