const INPUT: &str = include_str!("test_input.txt");
//const INPUT: &str = include_str!("real_input.txt"); 

use std::{collections::HashMap, println};

fn main() {
    let mut values: HashMap<i64, i64> = HashMap::new();

    INPUT.lines().for_each(|line| {
        
        let number = line.parse::<i64>().unwrap();
        if values.contains_key(&number) {
            let count = values.get(&number).unwrap() + 1;
            values.insert(number, count);
        } else {
            values.insert(number, 1);
        }
    });

    let mut sorted: Vec<_> = values.iter().collect();
    sorted.sort_by_key(|a| a.1);

    let length = sorted.len();

    //let one = (sorted[length - 1]).0;
    //let two = (sorted[length - 2]).0;
    //let three = (sorted[length - 3]).0;

    
    let one = (sorted[0]).0;
    let two = (sorted[1]).0;
    let three = (sorted[2]).0;

    println!("{:?} {:?} {:?}", one, two, three);
    println!("{:?}", one * two * three);
}
