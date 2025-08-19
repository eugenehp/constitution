//! # [Third Amendment](AMENDMENT3)
//!
//! No Soldier shall, in time of peace be quartered in any house, without the consent of the Owner, nor in time of war, but in a manner to be prescribed by law.
use once_cell::sync::Lazy;

/// # Third Amendment
///
/// No Soldier shall, in time of peace be quartered in any house, without the consent of the Owner, nor in time of war, but in a manner to be prescribed by law.
pub static AMENDMENT3: Lazy<&'static str> = Lazy::new(
    || r#"No Soldier shall, in time of peace be quartered in any house, without the consent of the Owner, nor in time of war, but in a manner to be prescribed by law."#,
);
