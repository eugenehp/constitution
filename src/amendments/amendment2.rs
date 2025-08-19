//! # [Second Amendment](AMENDMENT2)
//!
//! A well regulated Militia, being necessary to the security of a free State, the right of the people to keep and bear Arms, shall not be infringed.
use once_cell::sync::Lazy;

/// # Second Amendment
///
/// A well regulated Militia, being necessary to the security of a free State, the right of the people to keep and bear Arms, shall not be infringed.
pub static AMENDMENT2: Lazy<&'static str> = Lazy::new(
    || r#"A well regulated Militia, being necessary to the security of a free State, the right of the people to keep and bear Arms, shall not be infringed."#,
);
