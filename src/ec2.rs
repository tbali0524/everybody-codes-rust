//! Solutions for Story 2

pub mod ec2q01;
pub mod ec2q02;
pub mod ec2q03;
// pub mod ec2q04;
// pub mod ec2q05;
// pub mod ec2q06;
// pub mod ec2q07;
// pub mod ec2q08;
// pub mod ec2q09;
// pub mod ec2q10;
// pub mod ec2q11;
// pub mod ec2q12;
// pub mod ec2q13;
// pub mod ec2q14;
// pub mod ec2q15;
// pub mod ec2q16;
// pub mod ec2q17;
// pub mod ec2q18;
// pub mod ec2q19;
// pub mod ec2q20;

/// array of implemented solutions for the season
pub const PUZZLES: crate::ec::Season = [
    Some((ec2q01::metadata, ec2q01::solve)),
    Some((ec2q02::metadata, ec2q02::solve)),
    Some((ec2q03::metadata, ec2q03::solve)),
    None, // Some((ec2q04::metadata, ec2q04::solve)),
    None, // Some((ec2q05::metadata, ec2q05::solve)),
    None, // Some((ec2q06::metadata, ec2q06::solve)),
    None, // Some((ec2q07::metadata, ec2q07::solve)),
    None, // Some((ec2q08::metadata, ec2q08::solve)),
    None, // Some((ec2q09::metadata, ec2q09::solve)),
    None, // Some((ec2q10::metadata, ec2q10::solve)),
    None, // Some((ec2q11::metadata, ec2q11::solve)),
    None, // Some((ec2q12::metadata, ec2q12::solve)),
    None, // Some((ec2q13::metadata, ec2q13::solve)),
    None, // Some((ec2q14::metadata, ec2q14::solve)),
    None, // Some((ec2q15::metadata, ec2q15::solve)),
    None, // Some((ec2q16::metadata, ec2q16::solve)),
    None, // Some((ec2q17::metadata, ec2q17::solve)),
    None, // Some((ec2q18::metadata, ec2q18::solve)),
    None, // Some((ec2q19::metadata, ec2q19::solve)),
    None, // Some((ec2q20::metadata, ec2q20::solve)),
];
