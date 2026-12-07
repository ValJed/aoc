use std::cmp::Reverse;
use std::collections::HashMap;

use crate::day1_input::INPUT;

type Formatted<'a> = HashMap<&'a i32, i32>;

pub fn run() {
    let values = INPUT;

    let formatted = get_formatted(values);

    let res_1 = get_most_common(&formatted);

    println!("res_1: {:?}", res_1);

    let res_2 = get_least_common(&formatted);

    println!("res_2: {:?}", res_2);
}

fn get_formatted(values: &[i32]) -> Formatted<'_> {
    values.iter().fold(HashMap::new(), |mut map, num| {
        match map.get(&num) {
            Some(_) => {
                map.entry(num).and_modify(|val| *val += 1);
                // map[]
            }
            None => {
                map.insert(num, 1);
            }
        };

        map
    })
}

fn get_least_common(formatted: &Formatted) -> i32 {
    formatted
        .iter()
        .fold(vec![], |mut acc, num| {
            if acc.len() < 3 {
                acc.push((num.0, *num.1));
                acc.sort_by_key(|a| Reverse(a.1));
                return acc;
            }

            println!("acc first: {:?}", acc);
            if *num.1 < acc[0].1 {
                acc[0] = (num.0, *num.1);
                acc.sort_by_key(|a| Reverse(a.1));
            }

            acc
        })
        .into_iter()
        .map(|num| *num.0)
        .product()
}

fn get_most_common(formatted: &Formatted) -> i32 {
    formatted
        .iter()
        .fold(vec![], |mut acc, num| {
            if acc.len() < 3 {
                acc.push((num.0, *num.1));
                acc.sort_by_key(|a| a.1);
                return acc;
            }

            println!("acc first: {:?}", acc);
            if *num.1 > acc[0].1 {
                acc[0] = (num.0, *num.1);
                acc.sort_by_key(|a| a.1);
            }

            acc
        })
        .into_iter()
        .map(|num| *num.0)
        .product()
}
