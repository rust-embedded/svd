use super::*;
use crate::svd::DataType;

impl Parse for DataType {
    type Object = Self;
    type Error = SVDErrorAt;
    type Config = Config;

    fn parse(tree: &Node, config: &Self::Config) -> Result<Self, Self::Error> {
        let text = tree.get_text()?;

        Self::parse_str_with_case(text, config.case_sensitivity())
            .ok_or_else(|| SVDError::InvalidDatatype(text.into()).at(tree.id()))
    }
}
