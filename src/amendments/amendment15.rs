//! # Fifteenth Amendment
//! ## [Section 1](SECTION1)
//!
//! The right of citizens of the United States to vote shall not be denied or abridged by the United States or by any State on account of race, color, or previous condition of servitude–
//!
//! ## [Section 2](SECTION2)
//!
//! The Congress shall have power to enforce this article by appropriate legislation.
//!
use once_cell::sync::Lazy;

/// # Section 1
///
/// The right of citizens of the United States to vote shall not be denied or abridged by the United States or by any State on account of race, color, or previous condition of servitude–
pub static SECTION1: Lazy<&'static str> = Lazy::new(
    || r#"The right of citizens of the United States to vote shall not be denied or abridged by the United States or by any State on account of race, color, or previous condition of servitude–"#,
);

/// # Section 2
///
/// The Congress shall have power to enforce this article by appropriate legislation.
pub static SECTION2: Lazy<&'static str> = Lazy::new(
    || r#"The Congress shall have power to enforce this article by appropriate legislation."#,
);
