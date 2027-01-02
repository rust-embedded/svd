use super::*;

use crate::svd::ReadAction;
impl Parse for ReadAction {
    type Object = Self;
    type Error = SVDErrorAt;
    type Config = Config;

    fn parse(tree: &Node, config: &Self::Config) -> Result<Self, Self::Error> {
        let text = tree.get_text()?;

        Self::parse_str_with_case(text, config.case_sensitivity())
            .ok_or_else(|| SVDError::InvalidReadAction(text.into()).at(tree.id()))
    }
}
