use serde_json;
//use serde_yaml;
use std::fs;

use crate::models::Recipe;
use crate::models::recipe::Markdown;

pub fn parse_markdown_recipe(file_path: &str) -> Result<Recipe, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(file_path)?;
    Markdown::from_markdown(&content)
}

pub fn to_json(recipe: Recipe) -> Result<std::string::String, serde_json::Error> {
    serde_json::to_string_pretty(&recipe)
}

//pub fn save_recipe(recipe: Recipe) -> Result<(), std::io::Error> {
pub fn save_recipe(
    recipe: &Recipe,
    data_path: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = format!("{}/{}.md", data_path.unwrap_or("data/recipes"), recipe.id);
    let md = recipe.to_markdown()?;

    Ok(std::fs::write(path, &md)?)
}

pub fn update_recipe(
    recipe: Recipe,
    data_path: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = format!("{}/{}.md", data_path.unwrap_or("data/recipes"), recipe.id);
    match std::fs::exists(&path) {
        Ok(exists) => match exists {
            true => {
                let md = recipe.to_markdown()?;
                Ok(std::fs::write(path, &md)?)
            }
            false => Err(format!("File does not exists: {}", path))?,
        },
        Err(value) => Err(value)?,
    }
}

pub fn delete_recipe(
    recipe_id: &str,
    data_path: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = format!("{}/{}.md", data_path.unwrap_or("data/recipes"), recipe_id);
    match std::fs::exists(&path) {
        Ok(exists) => match exists {
            true => Ok(std::fs::remove_file(path)?),
            false => Err(format!("File does not exists: {}", path))?,
        },
        Err(value) => Err(value)?,
    }
}

pub fn list_recipes(path: Option<&str>) -> Result<Vec<Recipe>, Box<dyn std::error::Error>> {
    let files = std::fs::read_dir(path.unwrap_or("data/recipes"))?;

    let mut recipes: Vec<Recipe> = Vec::new();

    for file in files {
        let path = file?.path();
        if path.is_file()
            && let Some(extension) = path.extension()
            && extension == "md"
        {
            let file_path = path.to_string_lossy().to_string();
            match parse_markdown_recipe(&file_path) {
                Ok(value) => recipes.push(value),
                Err(e) => eprintln!("Could not parse file {}\n{}", &file_path, e),
            }
        }
    }
    Ok(recipes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static TEST_COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct TestEnv {
        test_dir: String,
    }

    impl TestEnv {
        fn new() -> Self {
            let test_id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
            let test_dir = format!("tests/data/recipes_{}", test_id);
            fs::create_dir_all(&test_dir).expect("Failed to create test dir");
            TestEnv { test_dir }
        }
    }

    impl Drop for TestEnv {
        fn drop(&mut self) {
            if Path::new(&self.test_dir).exists() {
                let _ = fs::remove_dir_all(&self.test_dir);
            }
        }
    }

    fn create_recipe(recipe_id: &str) -> Recipe {
        Recipe {
            id: recipe_id.to_string(),
            name: "Test Recipe".to_string(),
            ingredients: vec![],
            instructions: "Test instructions".to_string(),
            prep_time_minutes: 10,
            cook_time_minutes: 20,
        }
    }

    #[test]
    fn test_save_recipe() {
        let env = TestEnv::new();
        let recipe = create_recipe("recipe_001");
        let result = save_recipe(&recipe, Some(&env.test_dir));
        assert!(result.is_ok());

        let saved = parse_markdown_recipe(&format!("{}/recipe_001.md", env.test_dir));
        assert!(saved.is_ok());

        let saved_recipe = saved.unwrap();

        // Debug, use `cargo test -- --nocapture` to display
        println!("Original recipe: {:#?}", recipe);
        println!("Saved recipe: {:#?}", saved_recipe);

        assert!(saved_recipe.eq(&recipe));
    }

    #[test]
    fn test_update_recipe() {
        let env = TestEnv::new();
        let recipe = create_recipe("recipe_001");
        let result = update_recipe(recipe, Some(&env.test_dir));
        assert!(!result.is_ok());

        let mut recipe = create_recipe("recipe_001");
        let _ = save_recipe(&recipe, Some(&env.test_dir));
        recipe.name = "Test Recipe Updated".to_string();
        let result = update_recipe(recipe, Some(&env.test_dir));
        assert!(result.is_ok());
    }

    #[test]
    fn test_delete_recipe() {
        let env = TestEnv::new();
        let _ = create_recipe("recipe_001");
        let result = delete_recipe("recipe_001", Some(&env.test_dir));
        assert!(!result.is_ok());

        let recipe = create_recipe("recipe_001");
        let _ = save_recipe(&recipe, Some(&env.test_dir));
        let result = delete_recipe("recipe_001", Some(&env.test_dir));
        assert!(result.is_ok());
    }

    #[test]
    fn test_list_recipes() {
        let env = TestEnv::new();
        let _ = save_recipe(&create_recipe("recipe_001"), Some(&env.test_dir));
        let _ = save_recipe(&create_recipe("recipe_002"), Some(&env.test_dir));
        let result = list_recipes(Some(&env.test_dir));
        assert!(result.is_ok());
        assert!(result.unwrap().len() == 2);
    }
}
