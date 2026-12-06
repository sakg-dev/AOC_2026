use std::collections::HashMap;

pub fn solve(input: String) {
    let input = get_input(input);
    let tree = "#";
    let ground = ".";

    let part1 = part1(&input, tree, ground);
    let part2 = part2();

    println!("part 1: {:?}\npart 2: {:?}", part1, part2);
}

fn get_input(input: String) -> Vec<String> {
    // filter_map(|s| s.parse::<i32>().ok()).
    let input = input.split("\n").map(|s| s.to_string()).filter(|s| s.len() > 0).collect::<Vec<String>>();
    input
}

fn part1(rows: &Vec<String>, tree: &str, ground: &str) -> i32 {
    let mut cols_in_rows = vec!();
    for row in rows {
        // println!("{:?}\n\n", row);
        let cols = row.split("").enumerate().filter(|(_, c)|*c==tree).map(|(idx, _)| idx).collect::<Vec<_>>();
        cols_in_rows.push(cols);
    }

    let mut squares = 0;
    for (row_number, cols_in_row) in cols_in_rows.iter().enumerate() {
        for (idx, current_col_in_row) in cols_in_row.clone().into_iter().enumerate() {
            let next_cols_in_row = cols_in_row.clone().into_iter().enumerate().filter(|(i, _)| *i > idx).collect::<Vec<_>>();
            for (_, next_col_in_row) in next_cols_in_row {
                let gap = next_col_in_row - current_col_in_row;
                if row_number+gap > cols_in_rows.len()-1 {continue}
                let row_with_same_gap = &cols_in_rows[row_number+gap];
                if row_with_same_gap.contains(&current_col_in_row) && row_with_same_gap.contains(&next_col_in_row) {
                    squares += 1;
                }
            }
        }
    }
    squares
}

fn part2() {

}
