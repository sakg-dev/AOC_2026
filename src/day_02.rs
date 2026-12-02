use std::collections::HashMap;

pub fn solve(input: String) {
    let known_waypoints = vec!("r", "o", "y", "g", "b", "v");
    let starting_waypoint = "r";

    let input = get_input(input, &known_waypoints);

    let part1 = part1(&input, &known_waypoints, starting_waypoint);
    let part2 = part2(input, &known_waypoints, starting_waypoint);

    println!("part 1: {:?}\npart 2: {:?}", part1, part2);
}

fn get_input(input: String, known_waypoints: &Vec<&str>) -> Vec<String> {
    let input = input.split("").map(|w|w.to_string()).filter(|w|known_waypoints.contains(&w.as_str())).collect::<Vec<String>>();
    input
}

fn part1(waypoints: &Vec<String>, known_waypoints: &Vec<&str>, starting_waypoint: &str) -> i32 {
    let mut distance = 0;
    let starting_waypoint_idx = known_waypoints.iter().position(|&w| w==starting_waypoint).unwrap();
    let mut current_waypoint_idx = starting_waypoint_idx;

    for waypoint in waypoints {
        let mut idx = known_waypoints.iter().position(|&w| w==waypoint).unwrap();
        let mut jmp = idx as i32 - current_waypoint_idx as i32;
        if jmp <= 0 {
            current_waypoint_idx = starting_waypoint_idx;
            jmp = known_waypoints.len() as i32 + jmp;
        }
        distance += jmp;
        current_waypoint_idx = idx;
    }
    distance
}

fn part2(waypoints: Vec<String>, known_waypoints: &Vec<&str>, starting_waypoint: &str) -> i32{
    let mut freqs: HashMap<usize, u32> = HashMap::new();
    for waypoint in waypoints {
        let mut idx = known_waypoints.iter().position(|&w| w==waypoint).unwrap();
        if idx == 0 {idx = known_waypoints.len()}
        let a = freqs.entry(idx).or_insert(0);
        *a += 1;
    }

    let mut v = freqs.iter().collect::<Vec<_>>();
    v.sort();
    v.reverse();

    let mut waypoints = vec!();
    for (w_i, f) in v {
        for _ in 0..*f {
            let mut i = *w_i;
            if i == known_waypoints.len() {i=0};
            let waypoint = known_waypoints[i].to_string();
            waypoints.push(waypoint);
        }
    }
    part1(&waypoints, known_waypoints, starting_waypoint)
}
