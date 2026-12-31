//! Solutions for Story 4

pub mod ec4q01;
pub mod ec4q02;
pub mod ec4q03;
// pub mod ec4q04;
// pub mod ec4q05;
// pub mod ec4q06;
// pub mod ec4q07;
// pub mod ec4q08;
// pub mod ec4q09;
// pub mod ec4q10;
// pub mod ec4q11;
// pub mod ec4q12;
// pub mod ec4q13;
// pub mod ec4q14;
// pub mod ec4q15;
// pub mod ec4q16;
// pub mod ec4q17;
// pub mod ec4q18;
// pub mod ec4q19;
// pub mod ec4q20;

/// array of implemented solutions for the season
pub const PUZZLES: crate::ec::Season = [
    Some((ec4q01::metadata, ec4q01::solve)),
    Some((ec4q02::metadata, ec4q02::solve)),
    Some((ec4q03::metadata, ec4q03::solve)),
    None, // Some((ec4q04::metadata, ec4q04::solve)),
    None, // Some((ec4q05::metadata, ec4q05::solve)),
    None, // Some((ec4q06::metadata, ec4q06::solve)),
    None, // Some((ec4q07::metadata, ec4q07::solve)),
    None, // Some((ec4q08::metadata, ec4q08::solve)),
    None, // Some((ec4q09::metadata, ec4q09::solve)),
    None, // Some((ec4q10::metadata, ec4q10::solve)),
    None, // Some((ec4q11::metadata, ec4q11::solve)),
    None, // Some((ec4q12::metadata, ec4q12::solve)),
    None, // Some((ec4q13::metadata, ec4q13::solve)),
    None, // Some((ec4q14::metadata, ec4q14::solve)),
    None, // Some((ec4q15::metadata, ec4q15::solve)),
    None, // Some((ec4q16::metadata, ec4q16::solve)),
    None, // Some((ec4q17::metadata, ec4q17::solve)),
    None, // Some((ec4q18::metadata, ec4q18::solve)),
    None, // Some((ec4q19::metadata, ec4q19::solve)),
    None, // Some((ec4q20::metadata, ec4q20::solve)),
];
