const INPUT: &str = include_str!("test_input.txt");
// const INPUT: &str = include_str!("real_input.txt");

fn main() {
    let mut seed: Vec<char> = Vec::new();
    let mut start: i64 = 0;
    let mut length: i64 = 0;

    let seed_str = "Seed: ";
    let start_str = "Password start: ";
    let length_str = "Password length: ";

    INPUT.lines().for_each(|line| {
        if line.contains(&seed_str) {
            let pos = line.find(seed_str).unwrap();
            seed = line[pos + seed_str.len()..line.len()].chars().collect();
        } else if line.contains(start_str) {
            let pos = line.find(start_str).unwrap();
            start = line[pos + start_str.len()..line.len()].parse::<i64>().expect("REASON");
        } else if line.contains(length_str) {
            let pos = line.find(length_str).unwrap();
            length = line[pos + length_str.len()..line.len()].parse::<i64>().expect("REASON");
        }
    });

    let mut password: Vec<char> = Vec::new();

    for c in seed {
        password.push(c);
    } 

    let mut index = 1;
    while password.len() < (start + length).try_into().unwrap() {
        let chars_to_add = get_chars(index, password.clone());

        for c in chars_to_add {
            password.push(c);
        }
        index += 1;
    }

    let result = &password[((start - 1) as usize)..(start - 1 + length) as usize];
    let result_str = result.iter().cloned().collect::<String>();

    println!("{:?}", result_str);
}

fn get_chars(number: i64, line: Vec<char>) -> Vec<char> {
    let mut chars_to_add: Vec<char> = Vec::new();
    let offset = number + number - 1;
    let new_str = &line[(number - 1) as usize..offset as usize];
    
    for c in new_str.into_iter().rev() {
        chars_to_add.push(*c);
    }

    chars_to_add
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_letters_test() {   
        let mut result = get_chars(2, "abcdea".chars().collect());
        assert_eq!("cb".chars().collect::<Vec<_>>(), result);

        result = get_chars(3, "abcdeacb".chars().collect());
        assert_eq!("edc".chars().collect::<Vec<_>>(), result);

        result = get_chars(7, "abcdeacbedccaedebcaecdebca".chars().collect());
        assert_eq!("accdebc".chars().collect::<Vec<_>>(), result);
    }
}