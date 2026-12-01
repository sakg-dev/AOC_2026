use std::{
    fs,
    collections::HashMap
};

pub fn solve() {
    let input = get_input();
    let n = 3;

    let most_and_least_common_ints = find_most_and_least_common_ints(n, input);
    let part1 = part1(most_and_least_common_ints.0);
    let part2 = part2(most_and_least_common_ints.1);

    println!("part 1: {:?}\npart 2: {:?}", part1, part2);
}

fn get_input() -> Vec<i32> {
    let input = fs::read_to_string("day_01.txt").unwrap();
    let input = input.split("\n").filter_map(|s| s.parse::<i32>().ok()).collect::<Vec<i32>>();
    input
}

fn find_most_and_least_common_ints(n: u32, vec: Vec<i32>) -> (Vec<i32>, Vec<i32>) {
    let mut freqs: HashMap<i32, u32> = HashMap::new();
    for i in vec {
        let freq = freqs.entry(i).or_insert(0);
        *freq += 1;
    }

    let mut ints_with_freq = freqs.iter().collect::<Vec<_>>();

    ints_with_freq.sort_by(|x, y| y.1.cmp(x.1));
    let mut most_common_ints = vec!();
    for i in 0..n {
        most_common_ints.push(*ints_with_freq[i as usize].0)
    }

    ints_with_freq.sort_by(|x, y| x.1.cmp(y.1));
    let mut least_common_ints = vec!();
    for i in 0..n {
        least_common_ints.push(*ints_with_freq[i as usize].0)
    }

    (most_common_ints, least_common_ints)
}

pub fn part1(most_common_ints: Vec<i32>) -> i32 {
    let mut product_of_most_common_ints = 1;
    for a in most_common_ints { product_of_most_common_ints*=a }
    product_of_most_common_ints
}

pub fn part2(least_common_ints: Vec<i32>) -> i32 {
    let mut product_of_least_common_ints = 1;
    for a in least_common_ints { product_of_least_common_ints*=a }
    product_of_least_common_ints
}

