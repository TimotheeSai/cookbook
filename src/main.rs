mod cli;
mod errors;
mod ingredient_manager;
mod models;
mod recipe_manager;
//mod markdowns;

//use ingredient_manager::load_ingredients;
//use models::{Ingredient, Recipe};
//use recipe_manager::parse_markdown_recipe;

fn main() {
    cli::run();
    //match load_ingredients() {
    //    Ok(ingredients) => println!("All ingredients:\n{:#?}", ingredients),
    //    Err(e) => println!("Error ingredients: {}", e),
    //}
    //
    //match parse_markdown_recipe("data/recipes/recipe-001.md") {
    //    Ok(recipe) => println!("{:#?}", recipe),
    //    Err(e) => println!("Error recipe: {}", e),
    //}
}
