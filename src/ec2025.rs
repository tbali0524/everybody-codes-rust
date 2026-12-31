//! Solutions for season 2025

pub mod ec2025q01;
pub mod ec2025q02;
pub mod ec2025q03;
pub mod ec2025q04;
pub mod ec2025q05;
pub mod ec2025q06;
pub mod ec2025q07;
pub mod ec2025q08;
pub mod ec2025q09;
pub mod ec2025q10;
pub mod ec2025q11;
pub mod ec2025q12;
pub mod ec2025q13;
pub mod ec2025q14;
pub mod ec2025q15;
pub mod ec2025q16;
pub mod ec2025q17;
pub mod ec2025q18;
pub mod ec2025q19;
pub mod ec2025q20;

/// array of implemented solutions for the season
pub const PUZZLES: crate::ec::Season = [
    Some((ec2025q01::metadata, ec2025q01::solve)),
    Some((ec2025q02::metadata, ec2025q02::solve)),
    Some((ec2025q03::metadata, ec2025q03::solve)),
    Some((ec2025q04::metadata, ec2025q04::solve)),
    Some((ec2025q05::metadata, ec2025q05::solve)),
    Some((ec2025q06::metadata, ec2025q06::solve)),
    Some((ec2025q07::metadata, ec2025q07::solve)),
    Some((ec2025q08::metadata, ec2025q08::solve)),
    Some((ec2025q09::metadata, ec2025q09::solve)),
    Some((ec2025q10::metadata, ec2025q10::solve)),
    Some((ec2025q11::metadata, ec2025q11::solve)),
    Some((ec2025q12::metadata, ec2025q12::solve)),
    Some((ec2025q13::metadata, ec2025q13::solve)),
    Some((ec2025q14::metadata, ec2025q14::solve)),
    Some((ec2025q15::metadata, ec2025q15::solve)),
    Some((ec2025q16::metadata, ec2025q16::solve)),
    Some((ec2025q17::metadata, ec2025q17::solve)),
    Some((ec2025q18::metadata, ec2025q18::solve)),
    Some((ec2025q19::metadata, ec2025q19::solve)),
    Some((ec2025q20::metadata, ec2025q20::solve)),
];
