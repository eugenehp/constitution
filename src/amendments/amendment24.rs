//! # Twenty-Fourth Amendment
//! ## [Section 1](SECTION1)
//!
//! The right of citizens of the United States to vote in any primary or other election for President or Vice President, for electors for President or Vice President, or for Senator or Representative in Congress, shall not be denied or abridged by the United States or any State by reason of failure to pay any poll tax or other tax.
//!
//! ## [Section 2](SECTION2)
//!
//! The Congress shall have power to enforce this article by appropriate legislation.
//!
use once_cell::sync::Lazy;

/// # Section 1
///
/// The right of citizens of the United States to vote in any primary or other election for President or Vice President, for electors for President or Vice President, or for Senator or Representative in Congress, shall not be denied or abridged by the United States or any State by reason of failure to pay any poll tax or other tax.
pub static SECTION1: Lazy<&'static str> = Lazy::new(
    || r#"The right of citizens of the United States to vote in any primary or other election for President or Vice President, for electors for President or Vice President, or for Senator or Representative in Congress, shall not be denied or abridged by the United States or any State by reason of failure to pay any poll tax or other tax."#,
);

/// # Section 2
///
/// The Congress shall have power to enforce this article by appropriate legislation.
pub static SECTION2: Lazy<&'static str> = Lazy::new(
    || r#"The Congress shall have power to enforce this article by appropriate legislation."#,
);
