use std::collections::HashMap;

use crate::day2_input::INPUT;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

type Formatted = HashMap<char, i32>;

pub fn run() {
    let res_1 = get_distance(INPUT);

    println!("res_1: {:?}", res_1);

    let res_2 = get_rearranged_distance(INPUT);

    println!("res_2: {:?}", res_2);
}

fn get_rearranged_distance(values: &str) -> i32 {
    let mut distance = 0;
    let mut cur_color = COLORS[0];
    let mut inputs = format_input(values);

    loop {
        if inputs.is_empty() {
            break;
        }

        let instruction = get_next_instruction(&mut inputs, cur_color);
        let new_distance = get_instruction_distance(cur_color, instruction);
        distance += new_distance;
        cur_color = instruction;
    }

    distance
}

fn get_next_instruction(inputs: &mut Formatted, cur_color: char) -> char {
    match inputs.get(&cur_color) {
        Some(val) => {
            if *val == 1 {
                inputs.remove(&cur_color);
                return cur_color;
            }
            inputs.entry(cur_color).and_modify(|v| *v -= 1);

            cur_color
        }
        None => {
            let index = COLORS.iter().position(|color| color == &cur_color).unwrap();
            let prev = if index == 0 {
                &COLORS[&COLORS.len() - 1]
            } else {
                COLORS.get(index - 1).unwrap()
            };

            get_next_instruction(inputs, *prev)
        }
    }
}

fn format_input(values: &str) -> Formatted {
    values.chars().fold(HashMap::new(), |mut map, instruction| {
        map.entry(instruction)
            .and_modify(|val| *val += 1)
            .or_insert(1);
        map
    })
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
    fn test1() {
        assert_eq!(get_distance(&"roygbv"), 11);
        assert_eq!(get_distance(&"vbgyor"), 30);
        assert_eq!(get_distance(&"vvvvvv"), 35);
    }
    #[test]
    fn test2() {
        assert_eq!(get_rearranged_distance(&"vrvbvg"), 33);
        assert_eq!(get_rearranged_distance(&"groovyyoyo"), 55);
        assert_eq!(get_rearranged_distance(&"roygbvroygbvroygbv"), 103);
    }
}
