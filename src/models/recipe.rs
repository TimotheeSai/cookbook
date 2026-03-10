use crate::errors::RecipeError;
use indoc::formatdoc;
use serde::Deserialize;
use serde::Serialize;
//use serde_json;
//use crate::models::Ingredient;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecipeIngredient {
    id: String,
    quantity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Recipe {
    pub id: String,
    pub name: String,
    pub ingredients: Vec<RecipeIngredient>,
    //pub ingredients: Vec<(Ingredient, f64)>,
    #[serde(default)]
    pub instructions: String,
    pub prep_time_minutes: u32,
    pub cook_time_minutes: u32,
}

pub trait Markdown: Sized {
    fn from_markdown(content: &str) -> Result<Self, RecipeError>;
    fn to_markdown(&self) -> Result<String, RecipeError>;
    fn get_path(&self, path: Option<&str>) -> String;
}

impl Markdown for Recipe {
    fn from_markdown(content: &str) -> Result<Self, RecipeError> {
        let parts: Vec<&str> = content.split("---").collect();
        let mut recipe: Recipe = serde_yaml::from_str(parts[1])?;
        //recipe.instructions = parts[2]
        //    .trim()
        //    .replace("# Instructions\n", "")
        //    .trim()
        //    .to_string();
        recipe.instructions = parts[2].split("# Instructions\n").collect::<Vec<&str>>()[1]
            .trim()
            .to_string();
        Ok(recipe)
    }

    fn to_markdown(&self) -> Result<String, RecipeError> {
        let yaml = serde_yaml::to_string(self)?;
        Ok(formatdoc! {"
            ---
            {yaml}
            ---
            # Instructions

            {}
        ", self.instructions})
        //Ok(format!(
        //    "---\n{}\n---\n# Instructions\n\n{}",
        //    yaml, self.instructions
        //))
    }

    fn get_path(&self, path: Option<&str>) -> String {
        format!("{}/{}.md", path.unwrap_or("data/recipes"), &self.id)
    }
}

//impl std::fmt::Debug for Recipe {
//    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
//       write!(f, "{}", serde_json::to_string_pretty(self))
//    }
//}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    #[test]
    fn test_parse_recipe_from_markdown() {
        let markdown_content = indoc! {r#"
            ---
            id: test-001
            name: Test Recipe
            prep_time_minutes: 10
            cook_time_minutes: 20
            ingredients: []
            ---
            # Instructions
            Cook it well
        "#};
        let result = Recipe::from_markdown(markdown_content);
        assert!(result.is_ok());
        let recipe = result.unwrap();
        assert_eq!(recipe.name, "Test Recipe");
        assert_eq!(recipe.prep_time_minutes, 10);
    }

    #[test]
    fn test_parse_to_markdown() {
        let recipe = Recipe {
            id: "test-001".to_string(),
            name: "Test Recipe".to_string(),
            ingredients: vec![],
            instructions: "Cook it well".to_string(),
            prep_time_minutes: 10,
            cook_time_minutes: 20,
        };
        let result = recipe.to_markdown();

        assert!(result.is_ok());
        let markdown = result.unwrap();

        assert!(markdown.contains("Test Recipe"));
        assert!(markdown.contains("Cook it well"));
        let content = indoc! {r#"
            ---
            id: test-001
            name: Test Recipe
            ingredients: []
            instructions: Cook it well
            prep_time_minutes: 10
            cook_time_minutes: 20

            ---
            # Instructions

            Cook it well
        "#};

        assert!(markdown.eq(content));
    }

    #[test]
    fn test_parsing_keep_content() {
        let recipe = Recipe {
            id: "test-001".to_string(),
            name: "Test Recipe".to_string(),
            ingredients: vec![],
            instructions: "Cook it well".to_string(),
            prep_time_minutes: 10,
            cook_time_minutes: 20,
        };

        let stringified = Recipe::to_markdown(&recipe);
        assert!(stringified.is_ok());

        let parsed = Recipe::from_markdown(&stringified.unwrap());
        assert!(parsed.is_ok());

        assert_eq!(parsed.unwrap(), recipe);
    }
}
