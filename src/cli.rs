use crate::models::{Markdown, Recipe};
use crate::{errors::RecipeError, recipe_manager};
use indoc::printdoc;
use std::io::{self, BufRead};

fn clear_screen() {
    // ANSI escape cod
    // \x1B[2J - Clears the entire screen
    // \x1B[H or \x1B[1;1H - Moves cursor to top-left
    println!("\x1B[2J\x1B[H");
}

fn display_menu() {
    printdoc!(
        "
        \n=== Recipe Manager ===
        1. List all recipes
        2. View a recipe
        3. Create a new recipe
        4. Edit a recipe
        5. Delete a recipe
        6. Exit
        
    "
    )
}

fn read_user_input<T: std::str::FromStr>(prompt: &str) -> Result<T, RecipeError> {
    //clear_screen();
    //
    //if let Err(_) = choice.parse::<u32>() {
    //    eprintln!("Invalid input. Please enter a number.");
    //    continue;
    //}
    println!("{}", prompt);
    print!("> ");

    use std::io::Write;
    io::stdout().flush().ok();

    let mut input = String::new();
    io::stdin().read_line(&mut input).ok();

    input
        .trim()
        .parse::<T>()
        .map_err(|_| RecipeError::Invalid(format!("Wrong input, parsing error")))
}

fn check_recipe_exists(id: &str) -> Result<(), RecipeError> {
    match recipe_manager::list_recipes(None)?
        .into_iter()
        .map(|r| r.id)
        .collect::<Vec<String>>()
        .contains(&id.to_string())
    {
        true => Ok(()),
        false => Err(RecipeError::NotFound(format!("{id}"))),
    }
}

///- Calls list_recipes()
///- Displays each recipe nicely
///- Handles errors
fn handle_list_recipes() -> Result<(), RecipeError> {
    for recipe in recipe_manager::list_recipes(None)? {
        println!(" - {}: {} ", recipe.name, &recipe.get_path(None));
    }
    Ok(())
}

///- Asks user for recipe ID
///- Calls parse_markdown_recipe()
///- Displays recipe details
///- Handles errors
fn handle_view_recipe() -> Result<(), RecipeError> {
    //let choice = match read_user_input::<u32>("Enter recipe ID") {
    //    Ok(choice) => choice,
    //    Err(err) => return Err(RecipeError::Invalid(format!("Wrong input: {err}"))),
    //};

    let choice = read_user_input::<u32>("Enter recipe ID")?;
    if !recipe_manager::list_recipes(None)?
        .into_iter()
        .map(|r| r.id)
        .collect::<Vec<String>>()
        .contains(&choice.to_string())
    {
        return Err(RecipeError::NotFound(format!("{choice}")));
    }
    let recipe = recipe_manager::parse_markdown_recipe(&format!("data/recipes/{}.md", &choice))?;
    println!("{}", recipe.to_markdown()?);
    Ok(())
}

///- Prompts for recipe details (id, name, prep time, cook time, instructions)
///- Creates Recipe struct
///- Calls save_recipe()
///- Shows success/error message
fn handle_create_recipe() -> Result<(), RecipeError> {
    let name = read_user_input::<String>("Enter recipe name")?;
    let instructions = read_user_input::<String>("Instructions: ")?;
    let prep_time_minutes = read_user_input::<u32>("Prep time (minutes): ")?;
    let cook_time_minutes = read_user_input::<u32>("Cook time (minutes): ")?;

    let recipe = Recipe {
        id: name.clone(),
        name,
        ingredients: vec![],
        instructions,
        prep_time_minutes,
        cook_time_minutes,
    };

    recipe_manager::save_recipe(&recipe, None)?;
    Ok(())
}

///- Asks for recipe ID
///- Loads recipe
///- Lets user modify fields
///- Calls update_recipe()
fn handle_edit_recipe() -> Result<(), RecipeError> {
    let choice = read_user_input::<String>("Enter recipe ID")?;
    check_recipe_exists(&choice)?;

    Ok(())
}

///- Asks for recipe ID
///- Confirms deletion
///- Calls delete_recipe()
fn handle_delete_recipe() -> Result<(), RecipeError> {
    let choice = read_user_input::<String>("Enter recipe ID")?;
    check_recipe_exists(&choice)?;

    Ok(())
}

pub fn run() {
    clear_screen();
    loop {
        display_menu();
        let choice = read_user_input::<u32>("Choose an option (1-6)");

        clear_screen();

        if let Err(_) = choice {
            eprintln!("Invalid input. Please enter a number.");
            continue;
        }

        let result = match choice.unwrap() {
            1 => handle_list_recipes(),
            2 => handle_view_recipe(),
            3 => handle_create_recipe(),
            4 => Err(RecipeError::NotFound("handle_edit_recipes()".to_string())),
            5 => Err(RecipeError::NotFound("handle_delete_recipes()".to_string())),
            6 => {
                println!("Exit !");
                break;
            }
            _ => {
                eprintln!("Invalid choice, please try again");
                continue;
            }
        };

        if let Err(e) = result {
            eprintln!("❌ Error: {}", e);
        }
    }
}
