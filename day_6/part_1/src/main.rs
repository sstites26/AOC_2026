// const INPUT: &str = include_str!("test_input.txt");
const INPUT: &str = include_str!("real_input.txt");

use std::collections::HashSet;
use std::{collections::HashMap, println};

#[derive(Clone)]
#[derive(Debug)]
struct Light {
    id: i64,
    neighbors: HashSet<i64>
}

fn main() {
    let mut lights: HashMap<i64, Light> = HashMap::new();

    INPUT.lines().for_each(|line| {
        let light = parse_line(line);

        if !lights.contains_key(&light.id) {
            lights.insert(light.id, light.clone());
        } else {
            let ll = lights.get_mut(&light.id).unwrap();
            for n in &light.neighbors {
                ll.neighbors.insert(*n);
            }
        }

        for n in light.neighbors {
            if lights.contains_key(&n) {
                lights.get_mut(&n).unwrap().neighbors.insert(light.id);
            } else {
                let mut ns: HashSet<i64> = HashSet::new();
                ns.insert(light.id);
                lights.insert(n, Light{id: n, neighbors: ns} );
            }
        }
    });

    while lights.len() > 1 {
        let outer = get_outer(lights.clone());

        for outer_id in &outer {
            lights.remove(&outer_id);
        }

        for (key, value) in &mut lights {
            let mut nnn = &mut value.neighbors;
            for outer_id in &outer {
                nnn.remove(&outer_id);
            }
        }
    }

    for l in &lights {
        println!("{:?}", l);
    }
}

fn get_outer(lights: HashMap<i64, Light>) -> HashSet<i64> {
    let mut outer: HashSet<i64> = HashSet::new();

    for (key, value) in lights.into_iter() {
        if value.neighbors.len() <= 3 {
            outer.insert(key);
        }
    }

    outer
}

fn parse_line(line: &str) -> Light {
    let hyphen = line.chars().position(|c| c == '-').unwrap();
    let light_id = &line[0..hyphen];
    let neighbor_str = &line[hyphen + 1..line.len()];

    let tokens = neighbor_str.split(",");
    let mut neighbors: HashSet<i64> = HashSet::new();

    for token in tokens {
        neighbors.insert(token.parse::<i64>().unwrap());
    }

    Light{id: light_id.parse::<i64>().unwrap(), neighbors: neighbors} 
}   

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_line_test() {   
        let mut result = parse_line("1-7,8");
    }
}