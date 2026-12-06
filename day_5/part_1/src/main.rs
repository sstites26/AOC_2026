// const INPUT: &str = include_str!("test_input.txt");
const INPUT: &str = include_str!("real_input.txt");

use std::collections::HashSet;

#[derive(Copy, Clone)]
#[derive(Debug)]
#[derive(Eq, Hash, PartialEq)]
enum Symbol {
    Append,
    Mutliply,
    Divide,
    Replace,
    Octal,
    Back
}

fn main() {
    let parts: Vec<&str> = Vec::new();
    let mut instructions: Vec<(Symbol, i64)> = Vec::new();
    let mut replace_vector: Vec<Vec<i64>> = Vec::new();
    let mut total_results: HashSet<i64> = HashSet::new();

    INPUT.lines().for_each(|line| {
        let tokens = line.split(" ");

        for token in tokens {
            let instruction = get_instruction(token, &mut replace_vector);
            let mut instruction_entry: (Symbol, i64);
            instruction_entry = (instruction.0, instruction.1);
            instructions.push(instruction_entry);
        }
    });

    let mut all_results: HashSet<i64> = HashSet::new();
    let first_i = 0;
    for first_i in &instructions {
        let second_i = 0;
        for second_i in &instructions {
            let third_i = 0;
            for third_i in &instructions {
                let result = perform_instructions(*first_i, *second_i, *third_i, replace_vector.clone());
                all_results.insert(result);
            }
        }
    }
    // println!("{:?}", all_results);

    let mut total = 0;
    for s in all_results {
        total += s;
    }
    println!("{:?}", total);
}

fn perform_instructions(i1: (Symbol, i64), i2: (Symbol, i64), i3: (Symbol, i64), replace_vector: Vec<Vec<i64>>) -> i64 {
    let mut result = perform_instruction(i1, 0, replace_vector.clone());
    result = perform_instruction(i2, result, replace_vector.clone());
    result = perform_instruction(i3, result, replace_vector.clone());

    return result;
}

fn perform_instruction(instruction: (Symbol, i64), orig_value: i64, replace_vector: Vec<Vec<i64>>) -> i64 {
    let symbol = instruction.0;

    match symbol{
        Symbol::Append=> return append(orig_value, instruction.1),
        Symbol::Mutliply=> return multiply(orig_value, instruction.1),
        Symbol::Divide=> return divide(orig_value, instruction.1),
        Symbol::Replace=>{
            let values = &replace_vector[instruction.1 as usize].clone();
            return replace(orig_value, values[0], values[1])
        },
        Symbol::Octal=> return octal(orig_value),
        Symbol::Back=> return backspace(orig_value),
    }

    return 0;
}

fn append(orig: i64, value: i64) -> i64 {
    (orig * 10) + value
}

fn multiply(orig: i64, value: i64) -> i64 {
    orig * value
}

fn divide(orig: i64, value: i64) -> i64 {
    orig / value
}

fn replace(orig: i64, value: i64, replacement: i64) -> i64 {
    let orig_s: String = orig.to_string();
    let value_s: String = value.to_string();
    let replacement_s: String = replacement.to_string();

    let result = orig_s.replace(&value_s, &replacement_s);
    result.parse::<i64>().expect("REASON")
}

fn backspace(orig: i64) -> i64 {
    if orig < 10 {
        return 0;
    }

    let mut orig_s: String = orig.to_string();
    orig_s.pop();
    orig_s.parse::<i64>().expect("REASON")
}

fn octal(orig: i64) -> i64 {
    let mut remainders: Vec<i64> = Vec::new();
    let mut value = orig;
    while value > 0 {
        let remainder = value % 8;
        remainders.push(remainder);
        value = value / 8;
    }

    let mut result = 0;
    
    for r in remainders.into_iter().rev() {
        result = append(result, r);
    }

    return result;
}

fn get_instruction(instruction: &str, replace: &mut Vec<Vec<i64>>) -> (Symbol, i64) {
    let i: &str = &instruction[1..instruction.len() - 1];

    if i == "bksp" {
        (Symbol::Back, 0)
    } else if i == "oct" {
        (Symbol::Octal, 0)
    } else {
        if i.contains("->") {
            let tokens = i.split("->");
            let mut nums = Vec::new();
            for token in tokens {
                nums.push(token.parse::<i64>().expect("REASON"));
            }
            replace.push(nums);
            return (Symbol::Replace, (replace.len() - 1).try_into().unwrap());
        } 

        let c = i.chars().nth(0);
        if c == Some('*') {
            let n: &str = &i[1..i.len()];
            (Symbol::Mutliply, n.parse::<i64>().expect("REASON"))
        } else if c == Some('/') {
            let n: &str = &i[1..i.len()];
            (Symbol::Divide, n.parse::<i64>().expect("REASON"))
        } else {
            (Symbol::Append, i.parse::<i64>().expect("REASON"))
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_digits_test() {   
        let mut result = append(3, 3);
        assert_eq!(result, 33);

        result = append(4567, 3);
        assert_eq!(result, 45673);

        result = append(0, 76);
        assert_eq!(result, 76);

        result = multiply(4, 7);
        assert_eq!(result, 28);

        result = multiply(0, 123);
        assert_eq!(result, 0);

        result = multiply(123, 11);
        assert_eq!(result, 1353);

        result = divide(10, 5);
        assert_eq!(result, 2);

        result = divide(10, 4);
        assert_eq!(result, 2);

        result = divide(118, 7);
        assert_eq!(result, 16);

        result = divide(16, 7);
        assert_eq!(result, 2);

        result = replace(12345, 2, 3);
        assert_eq!(result, 13345);

        result = replace(6666, 6, 5);
        assert_eq!(result, 5555);

        result = replace(1234, 6, 8);
        assert_eq!(result, 1234);

        result = octal(173);
        assert_eq!(result, 255);

        result = octal(5596);
        assert_eq!(result, 12734);

        result = backspace(123);
        assert_eq!(result, 12);

        result = backspace(25);
        assert_eq!(result, 2);

        result = backspace(2);
        assert_eq!(result, 0);
    }
}