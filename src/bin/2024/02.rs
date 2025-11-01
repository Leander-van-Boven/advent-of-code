fn part1(input: &str) -> i32 {
    input.lines().filter(|line| {
        let numbers = line.split_whitespace().map(|n| n.parse().unwrap()).collect::<Vec<i32>>();
        let mut direction = 0;
        numbers.windows(2).all(|w| {
            let diff = w[1] - w[0];
            if direction == 0 {
                direction = diff.signum();
            }
            diff != 0 && diff.abs() <= 3 && direction == diff.signum()
        })
    }).count() as i32
}

fn part2(input: &str) -> i32 {
    input.lines().filter(|line| {
        let numbers = line.split_whitespace().map(|n| n.parse().unwrap()).collect::<Vec<i32>>();
        let mut direction = 0;
        let mut damper_used = false;
        numbers.windows(3).all(|w| {
            let diff = w[1] - w[0];
            if direction == 0 {
                direction = diff.signum();
            }
            if diff != 0 && diff.abs() <= 3 && direction == diff.signum() {
                return true
            }
            let diff2 = w[2] - w[0];
            diff2 != 0 && diff2.abs() <= 3 && direction == diff2.signum()
        })
    }).count() as i32
}

fn main() {
    let input = include_str!("../../inputs/2024/02.txt");

    // println!("part 1: {}", part1(input));
    println!("part 2: {}", part2(input));
}