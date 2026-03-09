use serde_json;
use std::fs::File;

use crate::models::Ingredient;

pub fn load_ingredients() -> Result<Vec<Ingredient>, Box<dyn std::error::Error>> {
    let file = File::open("data/ingredients.json")?;
    let ingredients: Vec<Ingredient> = serde_json::from_reader(file)?;
    Ok(ingredients)
    //serde_json::from_reader(file)
}
