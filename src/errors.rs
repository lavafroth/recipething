use std::fmt::Display;

#[derive(Debug)]
pub(crate) enum ParalilyError {
    AstParsing,
    MissingDocumentRoot,
    MissingNameHeading,
    NameHeadingEmpty,
    MissingIngredientName,
    MissingListAfterIngredient,
}

impl std::error::Error for ParalilyError {}

impl Display for ParalilyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            ParalilyError::AstParsing => "failed to parse input markdown file",
            ParalilyError::MissingDocumentRoot => "the markdown document has no root",
            ParalilyError::MissingNameHeading => "the document has no heading for the recipe name",
            ParalilyError::NameHeadingEmpty => "the heading for the recipe name is empty",
            ParalilyError::MissingIngredientName => {
                "expected an ingredient sub-heading after heading or steps"
            }
            ParalilyError::MissingListAfterIngredient => {
                "expected a list of steps to cook an ingredient after its name"
            }
        };
        write!(f, "{}", message)
    }
}
