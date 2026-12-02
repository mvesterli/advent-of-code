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

#[test]
fn part1() {
    let input = include_str!("../input/day2.txt").trim();
    let nums = input.chars().map(waypoint_num);

    let mut pos = 0;
    for num in nums {
        let mut travel = num - pos % 6;
        if travel <= 0 {
            travel += 6;
        }
        pos += travel;
    }
    assert_eq!(3856, pos);
}
