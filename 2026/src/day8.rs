#![cfg(test)]

#[test]
fn part1() {
    let mut seed: Vec<char> = "jshtfdmc".chars().collect();
    let password_start = 1345;
    let password_len = 16;

    let mut i = 1;
    while seed.len() < password_start + password_len {
        let mut extended = seed[i - 1..i + i - 1].to_vec();
        extended.reverse();
        seed.extend_from_slice(&extended);
        i += 1;
    }
    let res: String = seed[password_start - 1..password_start + password_len - 1]
        .iter()
        .collect();
    assert_eq!("jcmdfshfthmdftjc", res);
}
