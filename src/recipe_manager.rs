use serde_json;
use serde_yaml;
use std::fs;

use crate::models::recipe::Markdown;
use crate::models::{Ingredient, Recipe};

pub fn parse_markdown_recipe(file_path: &str) -> Result<Recipe, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(file_path)?;
    Ok(Markdown::from_markdown(&content)?)
}

pub fn to_json(recipe: Recipe) -> Result<std::string::String, serde_json::Error> {
    serde_json::to_string_pretty(&recipe)
}
