use std::collections::HashMap;

pub fn solve(input: String) {
    let input = get_input(input);

    let part1 = part1();
    let part2 = part2();

    println!("part 1: {:?}\npart 2: {:?}", part1, part2);
}

fn get_input(input: String) -> Vec<i32> {
    let input = input.split("\n").filter_map(|s| s.parse::<i32>().ok()).collect::<Vec<i32>>();
    input
}

fn part1() {

}

fn part2() {

}
