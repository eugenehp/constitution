//! # Twenty-First Amendment
//! ## [Section 1](SECTION1)
//!
//! The eighteenth article of amendment to the Constitution of the United States is hereby repealed.
//!
//! ## [Section 2](SECTION2)
//!
//! The transportation or importation into any State, Territory, or possession of the United States for delivery or use therein of intoxicating liquors, in violation of the laws thereof, is hereby prohibited.
//!
//! ## [Section 3](SECTION3)
//!
//! This article shall be inoperative unless it shall have been ratified as an amendment to the Constitution by conventions in the several States, as provided in the Constitution, within seven years from the date of the submission hereof to the States by the Congress.
//!
use once_cell::sync::Lazy;

/// # Section 1
///
/// The eighteenth article of amendment to the Constitution of the United States is hereby repealed.
pub static SECTION1: Lazy<&'static str> = Lazy::new(
    || r#"The eighteenth article of amendment to the Constitution of the United States is hereby repealed."#,
);

/// # Section 2
///
/// The transportation or importation into any State, Territory, or possession of the United States for delivery or use therein of intoxicating liquors, in violation of the laws thereof, is hereby prohibited.
pub static SECTION2: Lazy<&'static str> = Lazy::new(
    || r#"The transportation or importation into any State, Territory, or possession of the United States for delivery or use therein of intoxicating liquors, in violation of the laws thereof, is hereby prohibited."#,
);

/// # Section 3
///     
/// This article shall be inoperative unless it shall have been ratified as an amendment to the Constitution by conventions in the several States, as provided in the Constitution, within seven years from the date of the submission hereof to the States by the Congress.
pub static SECTION3: Lazy<&'static str> = Lazy::new(
    || r#"This article shall be inoperative unless it shall have been ratified as an amendment to the Constitution by conventions in the several States, as provided in the Constitution, within seven years from the date of the submission hereof to the States by the Congress."#,
);
