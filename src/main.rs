#![allow(warnings)]

mod utils;
use std::env;

mod day_01;
mod day_02;

#[warn(warnings)]
mod day_03;

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let day = args[1].parse::<u32>().expect("bad args");
    let input = utils::get_input(day).expect("can't get input");

    match day {
        1 => day_01::solve(input),
        2 => day_02::solve(input),
        3 => day_03::solve(input),
        _ => panic!("patience!")
    }
}
