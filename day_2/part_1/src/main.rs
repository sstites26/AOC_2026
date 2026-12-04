const INPUT: &str = include_str!("test_input.txt");
//const INPUT: &str = include_str!("real_input.txt");

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let mut total: i64 = 0;

    INPUT.lines().for_each(|line| {
        let mut position: i64 = 0;
        for (_i, c) in line.chars().enumerate() {
            let new_position = get_next_position(&position, &c);
            position = new_position.1;
            total += new_position.0;
        }
    });

    println!("{:?}", total);
}

fn get_next_position(current: &i64, letter: &char) -> (i64, i64) {
    let mut found = false;
    let mut count = 0;

    let mut index = current + 1;
    if index > 5 {
        index = 0;
    }
    while !found {
        if PATTERN[index as usize] == *letter {
            found = true;
            count += 1;
        } else {
            index += 1;
            count += 1;

            if index > 5 {
                index = 0;
            }
        }
    }

    (count, index)
}