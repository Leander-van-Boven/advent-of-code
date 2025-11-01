use std::collections::HashMap;

fn part1(input: &str) -> i32 {
    let mut first_column: Vec<i32> = Vec::new();
    let mut second_column: Vec<i32> = Vec::new();
    for line in input.lines() {
        let mut numbers = line.split_whitespace();
        first_column.push(numbers.next().unwrap().parse().unwrap());
        second_column.push(numbers.next().unwrap().parse().unwrap());
    }

    first_column.sort();
    second_column.sort();

    // return difference between each element in the first column and the second column
    first_column.iter().zip(second_column.iter()).fold(0, |dist, (a, b)| dist + (a - b).abs())
}

fn part2(input: &str) -> i32 {
    let mut first_column: Vec<i32> = Vec::new();
    let mut second_column: HashMap<i32, i32> = HashMap::new();
    for line in input.lines() {
        let mut numbers = line.split_whitespace();
        first_column.push(numbers.next().unwrap().parse().unwrap());

        let second = numbers.next().unwrap().parse().unwrap();
        second_column.entry(second).and_modify(|e| *e += 1).or_insert(1);
    }

    first_column.iter().fold(0, |sim, a| sim + second_column.get(a).unwrap_or(&0) * a)
}

fn main() {
    // Read input from 01.txt in src/inputs folder
    // each line consists of two numbers, the first column of numbers should be sorted into one array, the second column in its own
    let input = include_str!("../../inputs/2024/01.txt");
    // println!("part 1: {}", part1(input));
    println!("part 2: {}", part2(input));
}