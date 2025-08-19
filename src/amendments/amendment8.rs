//! # [Eighth Amendment](AMENDMENT8)
//!
//! Excessive bail shall not be required, nor excessive fines imposed, nor cruel and unusual punishments inflicted.
use once_cell::sync::Lazy;

/// # Eighth Amendment
///
/// Excessive bail shall not be required, nor excessive fines imposed, nor cruel and unusual punishments inflicted.
pub static AMENDMENT8: Lazy<&'static str> = Lazy::new(
    || r#"Excessive bail shall not be required, nor excessive fines imposed, nor cruel and unusual punishments inflicted."#,
);
