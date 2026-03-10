# Agent Development Guidelines

This document provides coding guidelines and workflows for agentic coding assistants working in this Rust-based repository.

## IMPORTANT: Code Writing Policy

**The agent is NOT allowed to write any Rust code directly.** Only the user will write the code. The agent's role is to:
- Guide and explain what code needs to be written
- Review and analyze existing code
- Suggest improvements and implementations
- Help debug and test
- Track progress and learning objectives
- Provide detailed instructions for the user to follow

## Build, Lint, and Test Commands

### Building
```bash
# Build the project in debug mode
cargo build

# Build with optimizations (release mode)
cargo build --release

# Check compilation without producing binary (faster)
cargo check
```

### Testing
```bash
# Run all tests
cargo test

# Run a specific test by name
cargo test test_name

# Run tests in a specific module
cargo test module_name::

# Run tests with output visibility
cargo test -- --nocapture

# Run tests in a specific file
cargo test --test integration_test_file_name

# Run doc tests only
cargo test --doc

# Run benchmarks
cargo bench
```

### Linting and Formatting
```bash
# Format code (do this before committing)
cargo fmt

# Check formatting without modifying files
cargo fmt -- --check

# Run clippy linter
cargo clippy

# Run clippy with all warnings as errors
cargo clippy -- -D warnings

# Fix auto-fixable clippy warnings
cargo clippy --fix
```

### Documentation
```bash
# Generate and open documentation
cargo doc --open

# Build documentation without opening
cargo doc --no-deps
```

## Code Style Guidelines

### General Principles
- Follow Rust standard conventions and idioms
- Use `cargo fmt` before committing to ensure consistent formatting
- Address all `cargo clippy` warnings before submitting code
- Write safe, idiomatic Rust code; avoid `unsafe` unless absolutely necessary and well-documented

### Imports and Modules
- Group imports in this order:
  1. Standard library (`std::`, `core::`)
  2. External crates
  3. Internal crate modules (`crate::`)
  4. Relative imports (use sparingly)
- Alphabetize imports within each group
- Use explicit imports rather than glob imports (`use module::*`)

Example:
```rust
use std::collections::HashMap;
use std::fs::File;

use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use crate::config::Config;
use crate::utils::helpers;
```

### Naming Conventions
- **Types/Structs/Enums**: `PascalCase` (e.g., `UserAccount`, `HttpRequest`)
- **Functions/Methods**: `snake_case` (e.g., `process_data`, `get_user_by_id`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_CONNECTIONS`, `DEFAULT_TIMEOUT`)
- **Variables**: `snake_case` (e.g., `user_id`, `connection_pool`)
- **Lifetimes**: lowercase, short and descriptive (e.g., `'a`, `'conn`)
- **Type parameters**: Single uppercase letter or `PascalCase` (e.g., `T`, `K`, `Value`)

### Type Usage
- Prefer explicit type annotations for public APIs
- Use type inference for local variables when the type is obvious
- Define type aliases for complex types that appear multiple times
- Use `Result<T, E>` for operations that can fail
- Use `Option<T>` for values that may be absent
- Avoid using `unwrap()` and `expect()` in production code; handle errors explicitly

Example:
```rust
// Good: Explicit return type for public function
pub fn fetch_user(id: u64) -> Result<User, DatabaseError> {
    // Implementation
}

// Good: Type inference for obvious cases
let count = users.len();

// Good: Type alias for clarity
type UserId = u64;
type UserCache = HashMap<UserId, User>;
```

### Error Handling
- Use `Result<T, E>` for fallible operations
- Create custom error types using `thiserror` or `anyhow` for application-level errors
- Use the `?` operator for error propagation
- Provide meaningful error messages with context
- Document error conditions in function documentation

Example:
```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("User {0} not found")]
    UserNotFound(u64),
    
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
}

pub fn process_user(id: u64) -> Result<User, AppError> {
    let user = fetch_user(id)?;
    validate_user(&user)?;
    Ok(user)
}
```

### Documentation
- Document all public APIs with `///` doc comments
- Include examples in doc comments when helpful
- Use `//!` for module-level documentation
- Explain complex algorithms or non-obvious code with regular comments
- Document panics, safety, and errors in function docs

Example:
```rust
/// Fetches a user from the database by ID.
///
/// # Arguments
/// * `id` - The unique identifier of the user
///
/// # Returns
/// Returns the user if found, or an error if the user doesn't exist or a database error occurs.
///
/// # Errors
/// Returns `AppError::UserNotFound` if no user with the given ID exists.
/// Returns `AppError::Database` if a database error occurs.
///
/// # Examples
/// ```
/// let user = fetch_user(42)?;
/// println!("User: {}", user.name);
/// ```
pub fn fetch_user(id: u64) -> Result<User, AppError> {
    // Implementation
}
```

### Testing
- Write unit tests in the same file using `#[cfg(test)]` module
- Place integration tests in the `tests/` directory
- Use descriptive test names that explain what is being tested
- Follow the Arrange-Act-Assert pattern
- Test both success and failure cases
- Use `#[should_panic]` for tests that expect panics

Example:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_creation_with_valid_data() {
        let user = User::new("alice", "alice@example.com");
        assert_eq!(user.name, "alice");
        assert_eq!(user.email, "alice@example.com");
    }

    #[test]
    fn test_fetch_user_returns_error_for_invalid_id() {
        let result = fetch_user(999);
        assert!(result.is_err());
    }
}
```

## Git Workflow

### Commits
- Write clear, concise commit messages
- Use present tense ("Add feature" not "Added feature")
- Reference issue numbers when applicable

### Before Committing
Run this checklist:
```bash
cargo fmt            # Format code
cargo clippy         # Lint code
cargo test           # Run all tests
cargo build          # Ensure it builds
```

## Additional Guidelines

- Prefer composition over inheritance (use traits and structs)
- Use `derive` macros for common trait implementations
- Leverage Rust's ownership system; avoid unnecessary clones
- Use pattern matching instead of multiple if-let or if statements
- Prefer iterators over manual loops when appropriate
- Keep functions small and focused on a single responsibility
- Avoid deeply nested code; use early returns or extract functions
