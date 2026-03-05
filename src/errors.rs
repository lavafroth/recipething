use std::fmt::Display;

#[derive(Debug)]
pub(crate) enum Error {
    AstParsing,
    MissingDocumentRoot,
    MissingNameHeading,
    NameHeadingEmpty,
    MissingIngredientName,
    MissingListAfterIngredient,
}

impl std::error::Error for Error {}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Error::AstParsing => "failed to parse input markdown file",
            Error::MissingDocumentRoot => "the markdown document has no root",
            Error::MissingNameHeading => "the document has no heading for the recipe name",
            Error::NameHeadingEmpty => "the heading for the recipe name is empty",
            Error::MissingIngredientName => {
                "expected an ingredient sub-heading after heading or steps"
            }
            Error::MissingListAfterIngredient => {
                "expected a list of steps to cook an ingredient after its name"
            }
        };
        write!(f, "{}", message)
    }
}
