

use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day01.txt")
        .expect("File failed to read"); 

    let p1 = part1(&input);
    println!("Part 1: {}", p1);

    let p2 = part2(&input);
    println!("Part 2: {}", p2);
}

fn part1(input: &str) -> i32 {
    let n = 100;
    let mut start_pos = 50;
    let mut count_of_zero = 0;

    for line in input.lines() {
        let line = line.trim();

        if line.is_empty() { continue; }

        let direction = &line[0..1];

        let distance: i32 = line[1..].parse().expect("Not a number");

        if direction == "R" {
            start_pos = (start_pos + distance) % n ;
        }
        else if direction == "L" {
                start_pos = ((start_pos - distance) % n + n) % n;
        }

        if start_pos == 0 {
            count_of_zero += 1;
        }
    }

    count_of_zero   
}

fn part2(input: &str) -> i32 {
    let n = 100;
    let mut start_pos = 50;
    let mut count_of_zero = 0;

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() { continue; }

        let direction = &line[0..1];
        let distance: i32 = line[1..].parse().expect("Not a number");

        if direction == "R" {
            let mut distance_to_first_zero = (n - start_pos) % n;
            if distance_to_first_zero == 0 {
                distance_to_first_zero = n;
            }

            if distance >= distance_to_first_zero {
                count_of_zero += 1;
                let remaining_distance = distance - distance_to_first_zero;
                count_of_zero += remaining_distance / n;
            }

        }

        else if direction == "L" {
            let mut distance_to_first_zero = start_pos % n;
            if distance_to_first_zero == 0 {
                distance_to_first_zero = n;
            }

            if distance >= distance_to_first_zero {
                count_of_zero += 1;
                let remaining_distance = distance -distance_to_first_zero;
                count_of_zero += remaining_distance / n;
            }            
        }

        if direction == "R" {
            start_pos = (start_pos + distance) % n;
        }

        else if direction == "L" {
            start_pos = ((start_pos - distance) % n + n) % n;
        }
    }
    count_of_zero
}

# [cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "R50\nL59\n";
        assert_eq!(day1(input), 1);
}
}