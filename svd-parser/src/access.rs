use super::*;

use crate::svd::Access;
impl Parse for Access {
    type Object = Self;
    type Error = SVDErrorAt;
    type Config = Config;

    fn parse(tree: &Node, config: &Self::Config) -> Result<Self, Self::Error> {
        let text = tree.get_text()?;

        Self::parse_str_with_case(text, config.case_sensitivity())
            .ok_or_else(|| SVDError::UnknownAccessType(text.into()).at(tree.id()))
    }
}

#[test]
fn test_access_case() {
    use crate::ValidateLevel;

    let parse = |text: &str, level| {
        let xml = format!("<access>{text}</access>");
        let doc = roxmltree::Document::parse(&xml).unwrap();
        let config = Config::default().validate_level(level);
        Access::parse(&doc.root_element(), &config).ok()
    };
    for level in [
        ValidateLevel::Disabled,
        ValidateLevel::Weak,
        ValidateLevel::Strict,
    ] {
        assert_eq!(parse("read-writeOnce", level), Some(Access::ReadWriteOnce));
        assert_eq!(parse("read-once", level), None);
        assert_eq!(
            parse("read-writeonce", level),
            level.is_disabled().then_some(Access::ReadWriteOnce)
        );
    }
}
