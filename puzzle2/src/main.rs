use std::fs;
use std::collections::HashMap;

fn main() {
    let solution: usize = part1(string_to_points("roygbv".to_string()));
    println!("Solution to puzzle 2 test 1.1: {}", solution);

    let solution: usize = part1(string_to_points("vbgyor".to_string()));
    println!("Solution to puzzle 2 test 1.2: {}", solution);

    let solution: usize = part1(string_to_points("vvvvvv".to_string()));
    println!("Solution to puzzle 2 test 1.3: {}", solution);

    let points: Vec<usize> = load_program("data.txt");
    let solution: usize = part1(points);
    println!("Solution to puzzle 2 part 1: {}", solution);

    let solution: usize = part2(string_to_points("vrvbvg".to_string()));
    println!("Solution to puzzle 2 test 2.1: {}", solution);

    let solution: usize = part2(string_to_points("groovyyoyo".to_string()));
    println!("Solution to puzzle 2 test 2.2: {}", solution);

    let solution: usize = part2(string_to_points("roygbvroygbvroygbv".to_string()));
    println!("Solution to puzzle 2 test 2.3: {}", solution);

    let points: Vec<usize> = load_program("data.txt");
    let solution: usize = part2(points);
    println!("Solution to puzzle 2 part 2: {}", solution);
}


fn load_program(filename: &str) -> Vec<usize> {
    let contents = fs::read_to_string(filename).expect("There is not file to load");
    let points = string_to_points(contents);

    return points;
}

fn string_to_points(string: String) -> Vec<usize> {
    // Translate to numbers based on repeated pattern.
    let points = string.trim().chars().map(|char| match char {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unknown char: {char:?}")
    }).collect();

    println!("{:?}", points);

    return points;
}

fn distance(position: usize, destination: usize) -> usize {
    // Repeated pattern of R O Y G B V
    let dist;
    if destination <= position {
        dist = 6 + destination - position;
    } else {
        dist = destination - position;
    }

    return dist
}

fn part1(points: Vec<usize>) -> usize {
    let mut total = 0;
    let mut last_pos = 0;  // Start on red.
    for point in points {
        total += distance(last_pos, point);
        last_pos = point;
    }
    return total;
}


fn part2(points: Vec<usize>) -> usize {
    // Optimal ordering R V B G Y O

    // Count occurence of each type.
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for point in &points {
        let count: &mut usize = counts.entry(*point).or_insert(0);
        *count += 1;
    }

    let mut total = 0;
    let mut last_pos = 0;
    for pos in [0, 5, 4, 3, 2, 1] {
        if counts.contains_key(&pos) {
            // Add distance difference (1 jump).
            total += distance(last_pos, pos);
            // Add jumps between identicals.
            total += 6 * (counts[&pos] - 1);

            last_pos = pos;
        }
    }

    return total;
}
