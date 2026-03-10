# Recipe Manager - CLI Application

A command-line recipe management application built with Rust. Learn Rust fundamentals while building a practical tool for managing recipes.

## Project Overview

This project implements a complete recipe management system with:
- **CRUD Operations**: Create, Read, Update, Delete recipes
- **File-based Storage**: Recipes stored as markdown files with YAML front matter
- **CLI Interface**: Interactive menu system for managing recipes
- **Error Handling**: Custom error types for precise error management
- **Testing**: Comprehensive test suite with thread-safe test isolation

## Quick Start

### Build the Project
```bash
cargo build
```

### Run the Application
```bash
cargo run
```

### Run Tests
```bash
cargo test
```

### Run Tests with Output
```bash
cargo test -- --nocapture
```

### Run a Specific Test
```bash
cargo test test_name
```

### Run Tests Sequentially (Instead of Parallel)
```bash
cargo test -- --test-threads=1
```

## Common Cargo Commands

### Building

```bash
# Build in debug mode (fast compilation, slower runtime)
cargo build

# Build in release mode (slow compilation, faster runtime)
cargo build --release

# Check compilation without building (fastest)
cargo check

# Check compilation with warnings
cargo clippy
```

### Testing

```bash
# Run all tests
cargo test

# Run specific test by name
cargo test test_save_recipe

# Run tests matching a pattern
cargo test test_save

# Show println! output from tests
cargo test -- --nocapture

# Run tests sequentially (no parallelization)
cargo test -- --test-threads=1

# Run only ignored tests
cargo test -- --ignored

# Run doc tests only
cargo test --doc
```

### Code Quality

```bash
# Format code (required before committing)
cargo fmt

# Check formatting without modifying
cargo fmt -- --check

# Run linter (clippy)
cargo clippy

# Run clippy with all warnings as errors
cargo clippy -- -D warnings

# Auto-fix clippy warnings
cargo clippy --fix
```

### Documentation

```bash
# Generate and open documentation
cargo doc --open

# Build documentation without opening
cargo doc --no-deps
```

### Dependencies

```bash
# Add a new dependency
cargo add package_name

# Add a dev dependency (for tests only)
cargo add --dev package_name

# Check for outdated dependencies
cargo outdated

# Update dependencies
cargo update
```

### Other Useful Commands

```bash
# Clean build artifacts
cargo clean

# List all projects in workspace
cargo workspaces list

# Run with backtrace for debugging
RUST_BACKTRACE=1 cargo run

# Full backtrace
RUST_BACKTRACE=full cargo run

# Check project structure
cargo tree

# Find duplicate dependencies
cargo tree --duplicates
```

## Project Structure

```
cookbook/
├── src/
│   ├── main.rs              # Entry point
│   ├── cli.rs               # CLI interface and menu system
│   ├── recipe_manager.rs    # CRUD operations
│   ├── ingredient_manager.rs # Ingredient management
│   ├── errors.rs            # Custom error types
│   └── models/
│       ├── mod.rs
│       ├── recipe.rs
│       └── ingredient.rs
├── data/
│   ├── ingredients.json     # Ingredient database
│   └── recipes/             # Recipe files (markdown)
├── Cargo.toml               # Project configuration
├── AGENTS.md                # Agent development guidelines
├── LEARNING_PROGRESS.md     # Learning outcomes and progress
└── README.md                # This file
```

## Recipe File Format

Recipes are stored as markdown files with YAML front matter:

```markdown
---
id: pasta-001
name: Simple Pasta
prep_time_minutes: 5
cook_time_minutes: 15
ingredients:
  - id: pasta
    quantity: 400
  - id: tomato-sauce
    quantity: 2
instructions: Boil pasta, add sauce, mix and serve
---
# Instructions

Boil water in a large pot. Add pasta and cook until al dente (about 10 minutes). Drain and mix with tomato sauce. Serve hot.
```

## Development Notes

### Code Style

- Run `cargo fmt` before committing
- Address all `cargo clippy` warnings
- Write tests for new functionality
- Use meaningful error messages

### Git Workflow

Use conventional commits:
- `feat(scope): description` - New feature
- `fix(scope): description` - Bug fix
- `docs(scope): description` - Documentation
- `test(scope): description` - Tests
- `refactor(scope): description` - Code refactoring

Example:
```bash
git commit -m "feat(cli): add recipe listing menu option"
git commit -m "docs(README): add quick start guide"
```

### Testing

- Write unit tests in the same file using `#[cfg(test)]`
- Place integration tests in `tests/` directory
- Use `TestEnv` struct for file system tests
- Follow Arrange-Act-Assert pattern

## Learning Resources

### Rust Fundamentals Covered

- **Ownership & Borrowing**: Understanding `String` vs `&str`
- **Error Handling**: `Result`, `Option`, custom error types
- **Pattern Matching**: `match`, `if let`
- **Memory Management**: Stack vs Heap, `Box<dyn>`
- **File I/O**: Reading and writing files
- **Traits**: Implementing custom traits
- **Macros**: Using and understanding Rust macros
- **Testing**: Unit tests, integration tests, test utilities
- **CLI**: Building interactive command-line applications

### Key Concepts

- **Result Type**: `Result<T, E>` for error handling
- **? Operator**: Error propagation shorthand
- **Lifetimes**: Reference validity with `'a` syntax
- **Closures**: Anonymous functions with `|param| body` syntax
- **Atomics**: Thread-safe counters with `AtomicUsize`
- **Raw Strings**: `r#"..."#` for literal strings

## Troubleshooting

### Common Compilation Errors

**Error: `cannot find function in this scope`**
- Make sure the function is defined or imported
- Check module visibility (functions need `pub` keyword)

**Error: `type mismatch`**
- Check that function return types match usage
- Verify `Result` and `Option` handling with `match` or `?`

**Error: `borrowed value does not live long enough`**
- Usually a lifetime issue
- Make sure references don't outlive the data they point to

### Runtime Issues

**Tests run in parallel but interfere with each other**
- Use `TestEnv` struct with unique directories
- Or run with `cargo test -- --test-threads=1`

**File not found errors**
- Check that files are in `data/recipes/` directory
- Verify file paths are correct (relative to project root)

## Next Steps

- Implement full CLI menu system (Phase 5)
- Add ingredient selection to recipe creation
- Create search/filter functionality
- Add export to different formats (JSON, PDF)
- Build web interface with Actix-web

## Contributing

Follow the guidelines in `AGENTS.md` for development standards.

## License

This is a learning project for understanding Rust fundamentals.
