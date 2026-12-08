use crate::day2_input::INPUT;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run() {
    let distance = get_distance(INPUT);

    println!("Final distance: {:?}", distance);
}

fn get_rearranged_distance(values: &str) -> i32 {
    let mut distance = 0;
    let mut cur_color = COLORS[0];

    for instruction in values.chars() {
        let new_distance = get_instruction_distance(cur_color, instruction);
        distance += new_distance;
        cur_color = instruction;
    }
    distance
}

fn get_distance(values: &str) -> i32 {
    let mut distance = 0;
    let mut cur_color = COLORS[0];

    for instruction in values.chars() {
        let new_distance = get_instruction_distance(cur_color, instruction);
        distance += new_distance;
        cur_color = instruction;
    }
    distance
}

fn get_instruction_distance(cur_color: char, new_color: char) -> i32 {
    let mut mv = 0;
    let mut index = COLORS.iter().position(|&col| cur_color == col).unwrap() as i32;

    loop {
        index += 1;

        match COLORS.get(index as usize) {
            Some(&col) => {
                mv += 1;
                if col == new_color {
                    break;
                }
            }
            None => {
                index = -1;
            }
        }
    }

    mv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(get_distance(&"roygbv"), 11);
    }
    #[test]
    fn case2() {
        assert_eq!(get_distance(&"vbgyor"), 30);
    }
    #[test]
    fn case3() {
        assert_eq!(get_distance(&"vvvvvv"), 35);
    }
}
