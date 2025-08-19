//! # [Ninth Amendment](AMENDMENT9)
//!
//! The enumeration in the Constitution, of certain rights, shall not be construed to deny or disparage others retained by the people.
use once_cell::sync::Lazy;

/// # Ninth Amendment
///
/// The enumeration in the Constitution, of certain rights, shall not be construed to deny or disparage others retained by the people.
pub static AMENDMENT9: Lazy<&'static str> = Lazy::new(
    || r#"The enumeration in the Constitution, of certain rights, shall not be construed to deny or disparage others retained by the people."#,
);
