const INPUT: &str = include_str!("test_input.txt");
// const INPUT: &str = include_str!("real_input.txt");

use cgmath::Point2;
use std::collections::HashMap;

fn main() {
    let mut all_letters: HashMap<&str, &str> = HashMap::new();
    let mut used_letters: Vec<&str> = Vec::new();
    let mut known_letters: HashMap<&str, Point2<i64>> = HashMap::new();

    INPUT.lines().for_each(|line| {
        let parsed_line = parse_line(line);

        all_letters.insert(parsed_line.0, parsed_line.1);
    });

    let shovel = all_letters.get_mut("SHOVEL").unwrap();
    let mut related_letters = get_letters(shovel);
    for l in &related_letters {
        used_letters.push(l);
    }

    while related_letters.len() > 0 {
        for letter in related_letters.clone() {
            related_letters = get_letters(all_letters.get_mut(letter).unwrap());
            
            for l in &related_letters {
                used_letters.push(l);
            }
        }
    }

    let mut index = used_letters.len();
    for l in used_letters.clone().into_iter().rev() {
        index -= 1;
        let temp = all_letters.get_mut(l).expect("REASON");
        if temp.contains("is at") {
            let point = get_position(&temp["is at".len() + 1..temp.len()], used_letters.clone());
            known_letters.insert(l, point);
            used_letters.remove(index);
        }
    }

    index = used_letters.len();
    for l in used_letters.clone().into_iter().rev() {
        index -= 1;
        let temp = all_letters.get_mut(l).expect("REASON");
        println!("WHAT ARE YOU AT {:?}", temp);
        if temp.contains("from") {
            *temp = &temp[3..temp.len()];
            let pos = temp.find("from ").unwrap();
            let new_temp = &temp[pos + 5..temp.len()];
            *temp = &temp[0..pos - 1];

            if known_letters.contains_key(new_temp) {
                let point = get_position_from(temp, new_temp, known_letters.clone());
                known_letters.insert(l, point);
                used_letters.remove(index);
            }
        }
    }

    index = used_letters.len();
    for l in used_letters.clone().into_iter().rev() {
        index -= 1;
        let temp = all_letters.get_mut(l).expect("REASON");
        if temp.contains("is between") {
            *temp = &temp["is between ".len()..temp.len()];
            let pos = temp.find(" and ").unwrap();
            let first = &temp[0..pos];
            let second = &temp[pos + 5..temp.len()];

            if known_letters.contains_key(first) && known_letters.contains_key(second) {
                let point = get_position_between(first, second, known_letters.clone());
                known_letters.insert(l, point);
                used_letters.remove(index);
            }
        }
    }
    

    for u in &used_letters {
        println!("{:?}", u);
    }

    index = used_letters.len();
    for l in used_letters.clone().into_iter().rev() {
        index -= 1;
        let temp = all_letters.get_mut(l).expect("REASON");
        println!("{:?}", temp);
        if temp.contains("from") {
            *temp = &temp[3..temp.len()];
            let pos = temp.find("from ").unwrap();
            let new_temp = &temp[pos + 5..temp.len()];
            *temp = &temp[0..pos - 1];

            if known_letters.contains_key(new_temp) {
                let point = get_position_from(temp, new_temp, known_letters.clone());
                known_letters.insert(l, point);
                used_letters.remove(index);
            }
        }
    }

    // for k in known_letters {
    //     println!("{:?}", k);
    // } 

    // for u in used_letters {
    //     println!("{:?}", u);
    // }
}

fn get_position_between(first: &str, second: &str, known_letters: HashMap<&str, Point2<i64>>) -> Point2<i64> {
    let first_point = known_letters.get(first);
    let second_point = known_letters.get(second);

    let new_x = (first_point.unwrap().x + second_point.unwrap().x) / 2;
    let new_y = (first_point.unwrap().y + second_point.unwrap().y) / 2;

    Point2{x: new_x, y: new_y}
}

fn get_position_from(points: &str, from_letter: &str, mut known_letters: HashMap<&str, Point2<i64>>) -> Point2<i64> {
    let comma_pos = points.find(",").unwrap();
    let first = &points[0..comma_pos];
    let second = &points[comma_pos + 1..points.len()];
    let one = first.parse::<i64>().expect("REASON");
    let two = second.parse::<i64>().expect("REASON");
    let origin_point = known_letters.get_mut(from_letter).unwrap();

    Point2{x: origin_point.x + one, y: origin_point.y + two}
}

fn get_position(instruction: &str, used_letters: Vec<&str>) -> Point2<i64> {
    let pos = instruction.find(",").unwrap();
    let first = &instruction[0..pos];
    let second = &instruction[pos + 1..instruction.len()];
    let point = Point2{x: first.parse::<i64>().expect("REASON"), y: second.parse::<i64>().expect("REASON")};
    point
}

fn get_letters(line: &str) -> Vec<&str> {
    let mut letters: Vec<&str> = Vec::new();
    let is_between = "is between";
    let and = " and ";
    let from = "from";

    if line.contains(is_between) {
        let mut pos = line.find(is_between).unwrap();
        let temp = &line[pos + is_between.len() + 1..line.len()];
        pos = temp.find(and).expect("REASON");
        let first = &temp[0..pos];
        let second = &temp[pos + and.len()..temp.len()];

        letters.push(first);
        letters.push(second);
    } else if line.contains(from) {
        let pos = line.find(from).unwrap();
        let letter = &line[pos + from.len() + 1..line.len()];
        letters.push(letter);
    }

    letters
}

fn parse_line(line: &str) -> (&str, &str) {
    let pos = line.find(" ").unwrap();
    let first = &line[0..pos];
    let second = &line[pos + 1..line.len()];

    (first, second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_letters_test() {   
        let result = get_letters("is between DGBD and MSKRT");
        assert_eq!(result[0], "DGBD");
        assert_eq!(result[1], "MSKRT");
    }
}