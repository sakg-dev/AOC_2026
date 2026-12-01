use std::{
    fs,
    collections::HashMap
};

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

fn main() -> Result<(), Box<dyn std::error::Error>>{
    let input = fs::read_to_string("input_1.txt")?;
    let input = input.split("\n").filter_map(|s| s.parse::<i32>().ok()).collect::<Vec<i32>>();
    let most_and_least_common_ints = find_most_and_least_common_ints(3, input);

    let mut product_of_most_common_ints = 1;
    for a in most_and_least_common_ints.0 { product_of_most_common_ints*=a }

    let mut product_of_least_common_ints = 1;
    for a in most_and_least_common_ints.1 { product_of_least_common_ints*=a }

    println!("{product_of_most_common_ints}, {product_of_least_common_ints}");

    Ok(())
}
