//! Solutions for Story 3

pub mod ec3q01;
pub mod ec3q02;
pub mod ec3q03;
// pub mod ec3q04;
// pub mod ec3q05;
// pub mod ec3q06;
// pub mod ec3q07;
// pub mod ec3q08;
// pub mod ec3q09;
// pub mod ec3q10;
// pub mod ec3q11;
// pub mod ec3q12;
// pub mod ec3q13;
// pub mod ec3q14;
// pub mod ec3q15;
// pub mod ec3q16;
// pub mod ec3q17;
// pub mod ec3q18;
// pub mod ec3q19;
// pub mod ec3q20;

/// array of implemented solutions for the season
pub const PUZZLES: crate::ec::Season = [
    Some((ec3q01::metadata, ec3q01::solve)),
    Some((ec3q02::metadata, ec3q02::solve)),
    Some((ec3q03::metadata, ec3q03::solve)),
    None, // Some((ec3q04::metadata, ec3q04::solve)),
    None, // Some((ec3q05::metadata, ec3q05::solve)),
    None, // Some((ec3q06::metadata, ec3q06::solve)),
    None, // Some((ec3q07::metadata, ec3q07::solve)),
    None, // Some((ec3q08::metadata, ec3q08::solve)),
    None, // Some((ec3q09::metadata, ec3q09::solve)),
    None, // Some((ec3q10::metadata, ec3q10::solve)),
    None, // Some((ec3q11::metadata, ec3q11::solve)),
    None, // Some((ec3q12::metadata, ec3q12::solve)),
    None, // Some((ec3q13::metadata, ec3q13::solve)),
    None, // Some((ec3q14::metadata, ec3q14::solve)),
    None, // Some((ec3q15::metadata, ec3q15::solve)),
    None, // Some((ec3q16::metadata, ec3q16::solve)),
    None, // Some((ec3q17::metadata, ec3q17::solve)),
    None, // Some((ec3q18::metadata, ec3q18::solve)),
    None, // Some((ec3q19::metadata, ec3q19::solve)),
    None, // Some((ec3q20::metadata, ec3q20::solve)),
];
