// const INPUT: &str = include_str!("test_input.txt");
const INPUT: &str = include_str!("real_input.txt");


const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let mut new_program : Vec<char> = Vec::new();
    let mut current_program = INPUT;

    println!("{:?}", current_program);

    let mut nlc = 'x';
    let mut find_char = 'r';
    let mut result = find_and_remove(current_program, &find_char, &mut nlc);
    for _i in 0..(result.1) {
        new_program.push(find_char);
    }

    current_program = &result.0;

    find_char = 'v';
    if(current_program.contains(find_char)) {
        result = find_and_remove(current_program, &find_char, &mut nlc);
        for _i in 0..(result.1) {
            new_program.push(find_char);
        }
    }   

    current_program = &result.0;

    find_char = 'b';
    if(current_program.contains(find_char)) {
        result = find_and_remove(current_program, &find_char, &mut nlc);
        for _i in 0..(result.1) {
            new_program.push(find_char);
        }
    }

    current_program = &result.0;

    find_char = 'g';
    if(current_program.contains(find_char)) {
        result = find_and_remove(current_program, &find_char, &mut nlc);
        for _i in 0..(result.1) {
            new_program.push(find_char);
        }
    }

    current_program = &result.0;

    find_char = 'y';
    if(current_program.contains(find_char)) {
        result = find_and_remove(current_program, &find_char, &mut nlc);
        for _i in 0..(result.1) {
            new_program.push(find_char);
        }
    }

    current_program = &result.0;

    find_char = 'o';
    if(current_program.contains(find_char)) {
        result = find_and_remove(current_program, &find_char, &mut nlc);
        for _i in 0..(result.1) {
            new_program.push(find_char);
        }
    }

    current_program = &result.0;

    let total = do_part_1(&new_program);

    println!("{:?}", total);
}

fn do_part_1(new_program: &Vec<char>) -> i64 {
    let mut total = 0;
    let mut position: i64 = 0;
    let s: String = new_program.into_iter().collect();
    for (_i, c) in s.chars().enumerate() {
        let new_position = get_next_position(&position, &c);
        position = new_position.1;
        total += new_position.0;
    }

    total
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

fn find_and_remove(program: &str, letter: &char, last_char: &mut char) -> (String, i64) {
    let pos = program.find(*letter).unwrap();
    *last_char = 'x';

    if pos != 0 {
        *last_char = program.chars().nth(pos - 1).unwrap();
        let mut index = 1;
        while last_char == letter && index < program.len() {
            *last_char = program.chars().nth(pos - index).unwrap();
            index += 1;
        }
    }

    let new_program = program.replace(*letter, "");
    let length_diff = program.len() - new_program.len();

    if pos == 0 && pos != new_program.len() {
        *last_char = new_program.chars().nth(new_program.len() - 1).unwrap();
    }

    (new_program, length_diff as i64)
}