//! # [Twenty-Seventh Amendment](AMENDMENT27)
//!
//! No law, varying the compensation for the services of the Senators and Representatives, shall take effect, until an election of Representatives shall have intervened.
use once_cell::sync::Lazy;

/// # Twenty-Seventh Amendment
///
/// No law, varying the compensation for the services of the Senators and Representatives, shall take effect, until an election of Representatives shall have intervened.
pub static AMENDMENT27: Lazy<&'static str> = Lazy::new(
    || r#"No law, varying the compensation for the services of the Senators and Representatives, shall take effect, until an election of Representatives shall have intervened."#,
);
