use std::collections::HashMap;

use AdventofCode2026::read_input;

const DAY: u8 = 1;

fn part1(input: &str) -> Vec<u64> {
    let lines = input.lines();
    let mut inputs: Vec<u64> = Vec::new();
    for number_str in lines
    {
        let number_parsed: u64 = number_str.parse().unwrap();
        inputs.push(number_parsed);
    }
    
    inputs.sort();
    let mut hashmap: HashMap<u64, u64> = HashMap::new();
    for number in inputs
    {
        let possible_grab = hashmap.get_mut(&number);
        match possible_grab
        {
            Some(grab) => {
                *grab = (*grab) + 1;
            }
            None => {
                hashmap.insert(number, 1);
            }
        }
    }
    let sorted_desc: Vec<u64> = Vec::new();
    let mut sorted: Vec<_> = hashmap.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));    // print the 3 most-common IDs
    Vec::from([sorted[0].0.clone(), sorted[1].0.clone() ,sorted[2].0.clone()])
}

fn part2(input: &str) -> Vec<u64> {
    let lines = input.lines();
    let mut inputs: Vec<u64> = Vec::new();
    for number_str in lines
    {
        let number_parsed: u64 = number_str.parse().unwrap();
        inputs.push(number_parsed);
    }
    
    inputs.sort();
    let mut hashmap: HashMap<u64, u64> = HashMap::new();
    for number in inputs
    {
        let possible_grab = hashmap.get_mut(&number);
        match possible_grab
        {
            Some(grab) => {
                *grab = (*grab) + 1;
            }
            None => {
                hashmap.insert(number, 1);
            }
        }
    }
    let sorted_desc: Vec<u64> = Vec::new();
    let mut sorted: Vec<_> = hashmap.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));    // print the 3 most-common IDs
    //Vec::from(sorted.iter().map(|x| x.0).collect());
    println!("{:?}", sorted);
    println!("{}", sorted.len());
    Vec::from([sorted[sorted.len()-1].0.clone(), sorted[sorted.len()-2].0.clone() ,sorted[sorted.len()-3].0.clone()])
}

fn main() {
    let input = read_input(DAY);
    let output_1 = part1(&input);
    let output_2 = part2(&input);
    println!("Part 1: {}",output_1[output_1.len()-1] * output_1[output_1.len()-2] * output_1[output_1.len()-3]);
    println!("Part 2: {}",output_2[0] * output_2[1] * output_2[2]);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
0
1
2
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE)[0], 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE)[0], 0);
    }
}