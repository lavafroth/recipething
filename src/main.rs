#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release
#![expect(rustdoc::missing_crate_level_docs)] // it's an example

use eframe::egui;
use markdown::{ParseOptions, mdast::Node, to_mdast};
use rfd::FileDialog;

use crate::recipe::RecipeWithMatrix;

mod errors;
mod recipe;

pub enum RecipeThing {
    Engine(RecipeEngine),
    Dashboard,
}

pub struct RecipeEngine {
    recipe_matrix: RecipeWithMatrix,
    completed: Vec<usize>,
    undo_stack: Vec<usize>,
}

impl eframe::App for RecipeThing {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        match self {
            RecipeThing::Engine(engine) => {
                if engine.ui(ctx) {
                    *self = RecipeThing::Dashboard;
                }
            }
            RecipeThing::Dashboard => {
                let mut path = None;
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.add_space(ui.available_height() / 2.0 - 32.0);
                    ui.vertical_centered(|ui| {
                        ui.heading(env!("CARGO_PKG_NAME"));
                        if ui.button("Open a recipe").clicked()
                            && let Some(pathbuf) = FileDialog::new().pick_file()
                        {
                            path.replace(pathbuf);
                        }
                    });
                });
                if let Some(path) = path {
                    let markdown_file = match std::fs::read_to_string(path) {
                        Ok(it) => it,
                        Err(err) => {
                            eprintln!("{:?}", err);
                            return;
                        }
                    };
                    let tree = match to_mdast(&markdown_file, &ParseOptions::default()) {
                        Ok(tree) => tree,
                        Err(_e) => {
                            eprintln!("{:?}", errors::Error::AstParsing);
                            return;
                        }
                    };

                    let Node::Root(root) = tree else {
                        eprintln!("{:?}", errors::Error::MissingDocumentRoot);
                        return;
                    };
                    let recipe = match recipe::from_markdown_ast_root(&root) {
                        Ok(it) => it,
                        Err(err) => {
                            eprintln!("{:?}", err);
                            return;
                        }
                    }
                    .build_matrix();
                    let completed = vec![0; recipe.len()];

                    *self = RecipeThing::Engine(RecipeEngine {
                        recipe_matrix: recipe,
                        completed,
                        undo_stack: vec![],
                    })
                }
            }
        }
    }
}
impl RecipeEngine {
    fn ui(&mut self, ctx: &egui::Context) -> bool {
        let up_next = self.recipe_matrix.up_next(&self.completed);
        let mut close_recipe = false;
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(
                    egui::RichText::new(&self.recipe_matrix.recipe.name)
                        .size(18.0)
                        .strong(),
                );
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    if ui.button("Undo").clicked() {
                        if let Some(ix) = self.undo_stack.pop() {
                            self.completed[ix] = 0;
                        }
                    }
                    if ui.button("Close").clicked() {
                        close_recipe = true;
                    }
                });
                ui.add_space(4.0);
                for ix in up_next {
                    let ingredient = &self.recipe_matrix.recipe.ingredients[ix];
                    let heading = egui::RichText::new(ingredient).size(16.0).strong();
                    ui.label(heading);
                    ui.add_space(4.0);

                    for step in self.recipe_matrix.recipe.ingredient_steps[ix].0.iter() {
                        ui.label(format!("\u{2022} {}", step.as_str()));
                    }
                    ui.add_space(4.0);
                    if ui.button("Done").clicked() {
                        self.undo_stack.push(ix);
                        self.completed[ix] = 1;
                    }
                    ui.add_space(8.0);
                }
            });
        });
        close_recipe
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init(); // Log to stderr (if you run with `RUST_LOG=debug`).
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 880.0]),
        ..Default::default()
    };
    eframe::run_native(
        env!("CARGO_PKG_NAME"),
        options,
        Box::new(|cc| {
            // This gives us image support:
            egui_extras::install_image_loaders(&cc.egui_ctx);
            cc.egui_ctx.set_pixels_per_point(1.8);
            cc.egui_ctx
                .style_mut(|style| style.spacing.button_padding = [6.0, 4.0].into());
            Ok(Box::new(RecipeThing::Dashboard))
        }),
    )?;
    Ok(())
}
