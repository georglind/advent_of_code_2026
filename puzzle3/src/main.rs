use std::fs;

fn main() {
    let grid = load_pattern("test1.txt");
    let solution: usize = part1(grid);
    // Should be 1
    println!("Solution to puzzle 3 test 1.1: {}", solution);

    let grid = load_pattern("test2.txt");
    let solution: usize = part1(grid);
    // Should be 2
    println!("Solution to puzzle 3 test 1.2: {}", solution);

    let grid = load_pattern("test3.txt");
    let solution: usize = part1(grid);
    // Should be 5
    println!("Solution to puzzle 3 test 1.3: {}", solution);

    let grid = load_pattern("data.txt");
    let solution: usize = part1(grid);
    // Should be ?
    println!("Solution to puzzle 3 part 1: {}", solution);

    let grid = load_pattern("test2.1.txt");
    let solution: usize = part2(grid);
    // Should be 1
    println!("Solution to puzzle 3 test 2.1: {}", solution);

    let grid = load_pattern("test2.2.txt");
    let solution: usize = part2(grid);
    // Should be 6
    println!("Solution to puzzle 3 test 2.2: {}", solution);

    let grid = load_pattern("test2.3.txt");
    let solution: usize = part2(grid);
    // Should be 196
    println!("Solution to puzzle 3 test 2.3: {}", solution);

    let grid = load_pattern("data.txt");
    let solution: usize = part2(grid);
    // Should be ?
    println!("Solution to puzzle 3 part 2: {}", solution);
}

fn load_pattern(filename: &str) -> Vec<Vec<char>> {
    let contents = fs::read_to_string(filename).expect("There is not file to load");
    let grid: Vec<Vec<char>> = contents.lines()
        .map(|line| line.chars().collect())
        .collect();

    return grid;
}


fn part1(grid: Vec<Vec<char>>) -> usize {
    let mut count: usize = 0;

    for row in 0..grid.len() {
        for column_tl in 0..(grid[row].len() - 1) {
            // Top left corner
            if grid[row][column_tl] == '.' {
                continue;
            }
            for column_tr in (column_tl + 1)..grid[row].len() {
                // Top right corner
                if grid[row][column_tr] == '.' {
                    continue;
                }
                // Check two other corners.
                let side_length = column_tr - column_tl; 

                // Not enough room below.
                if grid.len() <= row + side_length {
                    continue
                }

                if grid[row + side_length][column_tl] == '.' || grid[row + side_length][column_tr] == '.' {
                    continue;
                }
                count += 1;
            }
        }

    }

    return count;
}



fn part2(grid: Vec<Vec<char>>) -> usize {
    let mut count: usize = 0;

    for row_tl in 0..grid.len() {
        for column_tl in 0..(grid[row_tl].len() - 1) {
            // Top, left corner
            if grid[row_tl][column_tl] == '.' {
                continue;
            }
            for column_tr in (column_tl + 1)..grid[row_tl].len() {
                // TODO: Range could be smaller.
                for row_tr in row_tl..grid[0].len() {
                    // Top, right corner
                    if grid[row_tr][column_tr] == '.' {
                        continue;
                    }
                    // Check the two other corners.
                    let step_c = column_tr - column_tl; 
                    let step_r = row_tr - row_tl; 

                    // Not enough room below.
                    if grid.len() <= row_tr + step_c {
                        continue
                    }

                    // Not enough room to the left.
                    if (column_tl as isize - step_r as isize) < 0 {
                        continue
                    }

                    if grid[row_tl + step_c][column_tl - step_r] == '.' || grid[row_tr + step_c][column_tr - step_r] == '.' {
                        continue;
                    }
                    count += 1;    
                }
            }
        }

    }

    return count;
}