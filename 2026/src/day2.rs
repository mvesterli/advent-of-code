#![cfg(test)]

fn waypoint_num(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unsupported input"),
    }
}

fn count(nums: impl IntoIterator<Item = i32>) -> i32 {
    let mut pos = 0;
    for num in nums {
        let mut travel = num - pos % 6;
        if travel <= 0 {
            travel += 6;
        }
        pos += travel;
    }
    pos
}

#[test]
fn part1() {
    let input = include_str!("../input/day2.txt").trim();
    let nums = input.chars().map(waypoint_num);
    assert_eq!(3856, count(nums));
}

#[test]
fn part2() {
    let input = include_str!("../input/day2.txt").trim();
    let mut nums: Vec<_> = input.chars().map(waypoint_num).collect();
    nums.sort_by_key(|v| if *v == 0 { 0 } else { 6 - v });
    assert_eq!(6415, count(nums));
}
