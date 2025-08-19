//! # [Eighteenth Amendment](AMENDMENT18)
//! After one year from the ratification of this article the manufacture, sale, or transportation of intoxicating liquors within, the importation thereof into, or the exportation thereof from the United States and all territory subject to the jurisdiction thereof for beverage purposes is hereby prohibited.
//!
//! The Congress and the several States shall have concurrent power to enforce this article by appropriate legislation.
//!
//! This article shall be inoperative unless it shall have been ratified as an amendment to the Constitution by the legislatures of the several States, as provided in the Constitution, within seven years from the date of the submission hereof to the States by the Congress.
use once_cell::sync::Lazy;

/// # Eighteenth Amendment
/// After one year from the ratification of this article the manufacture, sale, or transportation of intoxicating liquors within, the importation thereof into, or the exportation thereof from the United States and all territory subject to the jurisdiction thereof for beverage purposes is hereby prohibited.
///
/// The Congress and the several States shall have concurrent power to enforce this article by appropriate legislation.
///
/// This article shall be inoperative unless it shall have been ratified as an amendment to the Constitution by the legislatures of the several States, as provided in the Constitution, within seven years from the date of the submission hereof to the States by the Congress.
pub static AMENDMENT18: Lazy<&'static str> = Lazy::new(|| {
    r#"After one year from the ratification of this article the manufacture, sale, or transportation of intoxicating liquors within, the importation thereof into, or the exportation thereof from the United States and all territory subject to the jurisdiction thereof for beverage purposes is hereby prohibited.

The Congress and the several States shall have concurrent power to enforce this article by appropriate legislation.

This article shall be inoperative unless it shall have been ratified as an amendment to the Constitution by the legislatures of the several States, as provided in the Constitution, within seven years from the date of the submission hereof to the States by the Congress."#
});
