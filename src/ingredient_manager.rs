use serde_json;
use std::fs::File;

use crate::errors::IngredientError;
use crate::models::Ingredient;

pub fn load_ingredients() -> Result<Vec<Ingredient>, IngredientError> {
    let file = File::open("data/ingredients.json")?;
    let ingredients: Vec<Ingredient> = serde_json::from_reader(file)?;
    Ok(ingredients)
    //serde_json::from_reader(file)
}
