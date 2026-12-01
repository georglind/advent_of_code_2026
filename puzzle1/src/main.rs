use std::fs;
use std::collections::HashMap;


fn main() {
    // Solve test.
    let numbers: Vec<usize> = load_numbers("test.txt");
    let solution: usize = part1(numbers);
    println!("Solution to puzzle 1 test 1: {}", solution);

    // Solve part1.
    let numbers: Vec<usize> = load_numbers("data.txt");
    let solution: usize = part1(numbers);
    println!("Solution to puzzle 1 part 1: {}", solution);

    // Solve test
    let numbers: Vec<usize> = load_numbers("test.txt");
    let solution: usize = part2(numbers);
    println!("Solution to puzzle 1 test 2: {}", solution);

    // Solve part2
    let numbers: Vec<usize> = load_numbers("data.txt");
    let solution: usize = part2(numbers);
    println!("Solution to puzzle 1 test 2: {}", solution);
}


fn load_numbers(filename: &str) -> Vec<usize> {
    let contents = fs::read_to_string(filename).expect("No such file");
    let numbers: Vec<usize> = contents
        .lines()
        .map(|line| line.trim().parse().expect("Not a number"))
        .collect();

    return numbers;
}


fn part1(numbers: Vec<usize>) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();

    for n in &numbers {
        let count: &mut usize = counts.entry(*n).or_insert(0);
        *count += 1;        
    }

    let mut sorted_counts: Vec<(usize, usize)> = counts.into_iter().collect();
    sorted_counts.sort_by(|a, b| b.1.cmp(&a.1));
    
    return sorted_counts[0].0 * sorted_counts[1].0 * sorted_counts[2].0;
}


fn part2(numbers: Vec<usize>) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();

    for n in &numbers {
        let count: &mut usize = counts.entry(*n).or_insert(0);
        *count += 1;        
    }

    let mut sorted_counts: Vec<(usize, usize)> = counts.into_iter().collect();
    sorted_counts.sort_by(|a, b| a.1.cmp(&b.1));
    
    return sorted_counts[0].0 * sorted_counts[1].0 * sorted_counts[2].0;
}