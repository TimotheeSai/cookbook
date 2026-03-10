use thiserror::Error;

#[derive(Error, Debug)]
pub enum RecipeError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("Recipe {0} not found")]
    NotFound(String),
    //#[error("Invalid recipe data: {0}")]
    //Invalid(String),
    //
    //#[error("Directory error: {0}")]
    //DirectoryError(String),
}

#[derive(Error, Debug)]
pub enum IngredientError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Yaml(#[from] serde_json::Error),
}
