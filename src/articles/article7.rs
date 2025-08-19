//! ## Article VII
//! The Ratification of the Conventions of nine States, shall be sufficient for the Establishment of this Constitution between the States so ratifying the Same.
//!
use once_cell::sync::Lazy;

/// # Article VII
///
/// The Ratification of the Conventions of nine States, shall be sufficient for the Establishment of this Constitution between the States so ratifying the Same.
pub static ARTICLE7: Lazy<&'static str> = Lazy::new(
    || r#"The Ratification of the Conventions of nine States, shall be sufficient for the Establishment of this Constitution between the States so ratifying the Same."#,
);
