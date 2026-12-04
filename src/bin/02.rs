use std::char;

use AdventofCode2026::read_input;

const DAY: u8 = 2;

fn part1(waypoints: &str) -> u64 {
    let mut distance_traveled = 0;
    let mut current_str = 'r'; // roygbv
    let mut roygbv = "roygbv".chars().cycle();
    for next_waypoint in waypoints.chars()
    {
        //println!("Waypoint: {}; current_str: {}, distance_traveled: {}", next_waypoint, current_str, distance_traveled);
        if next_waypoint == current_str
        {
            distance_traveled += 6;
            println!("Already a match, advance 6! current_str = {}, next_waypoint = {}", current_str, next_waypoint);
        } else {
            let mut distance_traveled_to_next = 1;
            while roygbv.next().unwrap().ne(&current_str)
            {

            }
            while roygbv.next().unwrap().ne(&next_waypoint)
            {
                distance_traveled_to_next += 1;
                println!("Iterated {} steps from current_str = {} to next_waypoint = {}", distance_traveled_to_next, current_str, next_waypoint);
            }
            current_str = next_waypoint;
            distance_traveled += distance_traveled_to_next;
            println!("Not an initial match; iterated {}! current_str = {}, next_waypoint = {}", distance_traveled_to_next, current_str, next_waypoint);
        }
    }
    distance_traveled
}

fn part2(waypoints: &str) -> u64 {
    let mut distance_traveled = 0;
    let mut current_str = 'r'; // roygbv
    let mut roygbv = "roygbv".chars().cycle();
    let mut new_waypoints: &str = "";
    let mut roygbv_count: Vec<u64> = vec![0,0,0,0,0,0];
    for waypoint in waypoints.chars()
    {
        match waypoint
        {
            'r' => roygbv_count[0] += 1,
            'o' => roygbv_count[1] += 1,
            'y' => roygbv_count[2] += 1,
            'g' => roygbv_count[3] += 1,
            'b' => roygbv_count[4] += 1,
            'v' => roygbv_count[5] += 1,
            _ => panic!("Unexpected character! {}", waypoint)
        }
    }
    for transfer in (1..=5).rev()
    {
        println!("transfer: {}", transfer as u64);
        if roygbv_count[transfer] > 0
        {
            distance_traveled += transfer as u64;
            println!("Distance_traveled between non-same waypoints: {}", transfer as u64);
            break;
        }
    }
    println!("{:?}", roygbv_count);
    distance_traveled += roygbv_count[0] * 6 + roygbv_count[1] * 6 + roygbv_count[2] * 6 + 
    roygbv_count[3] * 6 + roygbv_count[4] * 6 + roygbv_count[5] * 6;
    distance_traveled
}

fn main() {
    let input = read_input(DAY); // roygbv
    println!("Part 1: {}", part1(&input)); // 2753 < N < 5820 // 3529
    println!("Part 2: {}", part2(&input)); // N < 5820 < 5825
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
paste the example here
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}