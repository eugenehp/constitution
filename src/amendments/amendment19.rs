//! # [Nineteenth Amendment](AMENDMENT19)
//! The right of citizens of the United States to vote shall not be denied or abridged by the United States or by any State on account of sex.
//!
//! Congress shall have power to enforce this article by appropriate legislation.
use once_cell::sync::Lazy;

/// # Nineteenth Amendment
/// The right of citizens of the United States to vote shall not be denied or abridged by the United States or by any State on account of sex.
///
/// Congress shall have power to enforce this article by appropriate legislation.
pub static AMENDMENT19: Lazy<&'static str> = Lazy::new(|| {
    r#"The right of citizens of the United States to vote shall not be denied or abridged by the United States or by any State on account of sex.

Congress shall have power to enforce this article by appropriate legislation."#
});
