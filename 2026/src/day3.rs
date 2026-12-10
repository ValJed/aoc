use std::collections::HashMap;
use std::collections::HashSet;

use crate::day3_input::INPUT;

type Formatted = HashMap<usize, HashSet<usize>>;

pub fn run() {
    let input = get_formatted(INPUT);
    let res_1 = scan_forest(input);

    println!("res_1: {:?}", res_1);
}

fn scan_forest(values: Formatted) -> i32 {
    let mut squares = 0;
    for (line_index, range) in &values {
        for tree in range {
            for other in range {
                if other <= tree {
                    continue;
                }

                let distance = other - tree;
                let check_line = line_index + distance;
                if let Some(range) = values.get(&check_line)
                    && range.contains(tree)
                    && range.contains(other)
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn get_formatted(values: &str) -> Formatted {
    values
        .lines()
        .enumerate()
        .fold(HashMap::new(), |mut acc, (index, line)| {
            let trees = line
                .chars()
                .enumerate()
                .fold(HashSet::new(), |mut positions, (i, pos)| {
                    if pos == '#' {
                        positions.insert(i);
                    }
                    positions
                });

            acc.insert(index, trees);
            acc
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        // assert_eq!();
    }
    #[test]
    fn test2() {
        // assert_eq!();
    }
}
