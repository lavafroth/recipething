use markdown::{ParseOptions, mdast::Node, to_mdast};

mod errors;
mod recipe;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = "input.md";
    let markdown_file = std::fs::read_to_string(path)?;
    let tree = match to_mdast(&markdown_file, &ParseOptions::default()) {
        Ok(tree) => tree,
        Err(_e) => {
            return Err(Box::new(errors::ParalilyError::AstParsing));
        }
    };

    let Node::Root(root) = tree else {
        return Err(Box::new(errors::ParalilyError::MissingDocumentRoot));
    };
    let recipe = recipe::from_markdown_ast_root(&root)?.build_matrix();
    let completed = vec![0; recipe.len()];
    // let completed = vec![1, 1, 0, 1];
    let up_next = recipe.up_next(&completed);
    println!("{:?}", up_next);
    println!("{:?}", recipe.matrix);

    Ok(())
}
