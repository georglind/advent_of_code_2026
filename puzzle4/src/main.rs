use std::fs;


fn main() {
    let contents = fs::read_to_string("test1.txt").expect("File should exist");
    let solution: usize = contents.lines().map(count_line).sum();
    println!("The solution to puzzle4 test 1.1: {:?}", solution);

    let contents = fs::read_to_string("data.txt").expect("File should exist");
    let solution: usize = contents.lines().map(count_line).sum();
    println!("The solution to puzzle4 part 1: {:?}", solution);

    let contents = fs::read_to_string("test2.txt").expect("File should exist");
    let solution: usize = count_line(&String::from_iter(contents.chars().filter(|c| *c != '\n')));
    println!("The solution to puzzle4 test 2: {:?}", solution);

    let contents = fs::read_to_string("data.txt").expect("File should exist");
    let solution: usize = count_line(&String::from_iter(contents.chars().filter(|c| *c != '\n')));
    println!("The solution to puzzle4 part 2: {:?}", solution);
}


fn count_line(line: &str) -> usize {

    let line_length = line.len();

    let mut shortest_length: usize = line_length;

    // Try a given line_length.
    for i in 1..line_length {
        if test_length(line, i) {
            shortest_length = i;
            break;
        }
    }

    // print!("{:?}", line);
    // println!(" {:?}", shortest_length);

    return shortest_length;
}


fn test_length(line: &str, length: usize) -> bool {
    let mut pattern = vec!['-'; length];

    for (i, c) in line.chars().enumerate() {
        if c == '?' {
            continue;
        }

        // Check if pattern works.
        if pattern[i % length] == '-' {
            pattern[i % length] = c;
        } else if pattern[i % length] != c {
            return false;
        }
    }

    return true;
}
