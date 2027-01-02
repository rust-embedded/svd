use super::*;

impl Parse for crate::svd::Protection {
    type Object = Self;
    type Error = SVDErrorAt;
    type Config = Config;

    fn parse(tree: &Node, config: &Self::Config) -> Result<Self, Self::Error> {
        let text = tree.get_text()?;

        Self::parse_str_with_case(text, config.case_sensitivity())
            .ok_or_else(|| SVDError::InvalidProtection(text.into()).at(tree.id()))
    }
}
