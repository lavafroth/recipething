use crate::errors;
use markdown::mdast::Heading;
use markdown::mdast::List;
use markdown::mdast::ListItem;
use markdown::mdast::Node;

use markdown::mdast::Paragraph;
use markdown::mdast::Root;
use markdown::mdast::Text;

#[derive(Debug)]
pub struct Recipe {
    pub(crate) name: String,
    pub(crate) ingredients: Vec<String>,
    pub(crate) ingredient_steps: Vec<Steps>,
}

#[derive(Debug, Clone)]
pub struct Steps(Vec<String>);

#[derive(Debug)]
pub struct RecipeWithMatrix {
    recipe: Recipe,
    pub matrix: Vec<Vec<usize>>,
    // pub dependencies: Vec<usize>,
}

impl Recipe {
    pub fn build_matrix(self) -> RecipeWithMatrix {
        let mut matrix = vec![vec![0; self.ingredients.len()]; self.ingredients.len()];
        // let mut dependencies = vec![0; self.ingredients.len()];
        for (ingr_ix, ingredient) in self.ingredients.iter().enumerate() {
            let ingredient = ingredient.to_lowercase();
            for (step_ix, steps) in self.ingredient_steps.iter().enumerate() {
                //
                for step in steps.0.iter() {
                    if step.to_lowercase().contains(&ingredient)
                        && step_ix != ingr_ix
                        && matrix[step_ix][ingr_ix] != 1
                    {
                        matrix[step_ix][ingr_ix] = 1;
                        matrix[step_ix][step_ix] += 1;
                        // dependencies[step_ix] += 1;
                    }
                }
            }
        }
        RecipeWithMatrix {
            recipe: self,
            matrix,
            // dependencies,
        }
    }
}

#[derive(Debug)]
pub struct Ingredient {
    name: String,
    steps: Steps,
}

impl RecipeWithMatrix {
    pub fn len(&self) -> usize {
        self.matrix.len()
    }
    pub fn up_next(&self, completed: &[usize]) -> Vec<Ingredient> {
        let mut ingredients = vec![];
        for (ix, row) in self.matrix.iter().enumerate() {
            let mut dot_product = 0;
            for (x, y) in row.iter().zip(completed) {
                dot_product += x * y;
            }

            if self.matrix[ix][ix] == dot_product && completed[ix] != 1 {
                // if self.dependencies[ix] == dot_product {
                // TODO: use lifetimes later
                ingredients.push(Ingredient {
                    name: self.recipe.ingredients[ix].clone(),
                    steps: self.recipe.ingredient_steps[ix].clone(),
                })
            }
        }

        ingredients
    }
}

pub(crate) fn from_markdown_ast_root(root: &Root) -> Result<Recipe, errors::ParalilyError> {
    let mut children = root.children.iter();
    let Some(Node::Heading(Heading {
        children: recipe_name_heading,
        depth: 1,
        ..
    })) = children.next()
    else {
        return Err(errors::ParalilyError::MissingNameHeading);
    };
    let Some(Node::Text(Text {
        value: recipe_name, ..
    })) = recipe_name_heading.first()
    else {
        return Err(errors::ParalilyError::NameHeadingEmpty);
    };

    let mut ingredients = vec![];
    let mut ingredient_steps = vec![];
    while let Some(child) = children.next() {
        let Node::Heading(Heading {
            children: ingredient_name_heading,
            depth: 2,
            ..
        }) = child
        else {
            return Err(errors::ParalilyError::MissingIngredientName);
        };

        let Some(Node::Text(Text {
            value: ingredient_name,
            ..
        })) = ingredient_name_heading.first()
        else {
            return Err(errors::ParalilyError::MissingIngredientName);
        };
        ingredients.push(ingredient_name.to_owned());

        let Some(Node::List(List {
            children: list_items,
            ..
        })) = children.next()
        else {
            return Err(errors::ParalilyError::MissingListAfterIngredient);
        };

        let mut steps = Steps(vec![]);
        for item in list_items {
            let Node::ListItem(ListItem {
                children: list_paragraphs,
                ..
            }) = item
            else {
                // ignore non list items
                continue;
            };

            let Some(Node::Paragraph(Paragraph {
                children: paragraph,
                ..
            })) = list_paragraphs.first()
            else {
                continue;
            };

            let mut step = String::new();
            for fragment in paragraph {
                match fragment {
                    Node::Text(Text { value, .. }) => {
                        step.push_str(value);
                    }
                    Node::Break(_) => {
                        step.push_str(" ");
                    }
                    _ => {}
                }
            }

            steps.0.push(step);
        }
        ingredient_steps.push(steps);
    }

    Ok(Recipe {
        name: recipe_name.clone(),
        ingredients: ingredients,
        ingredient_steps,
    })
}
