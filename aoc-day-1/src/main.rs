use std::fs::File;
use std::io;

enum Dir {
    L, R
}

struct Rotation {
    dir: Dir,
    val: i32,
}

impl Rotation {

    fn from_str(s: &str) -> Self {
        Self {
            dir: if s.starts_with('L') {Dir::L} else {Dir::R},
            val: s[1..].parse::<i32>().expect("Cannot parse rotation val"),
        }
    }
}

const POS_START: i32 = 50;
const DIAL_LEN: i32 = 100;

#[allow(dead_code)]
fn find_password_part_1(rotations: &[Rotation]) -> i32 {
    let mut password = 0;
    let mut position = POS_START;

    for rotation in rotations {
        match rotation.dir {
            Dir::L => {
                position = ((position - rotation.val) % DIAL_LEN + DIAL_LEN) % DIAL_LEN;
            }
            Dir::R => {
                position = (position + rotation.val) % DIAL_LEN;
            }
        }

        if position == 0 {
            password += 1;
        }
    }

    password
}

#[allow(dead_code)]
fn find_password_part_2(rotations: &[Rotation]) -> i32 {
    let mut password = 0;
    let mut position = POS_START;
    let mut prev_position: i32;

    for rotation in rotations {
        prev_position = position;

        let times_dial_rotated = rotation.val / DIAL_LEN;
        let delta_pos = rotation.val % DIAL_LEN;

        password += times_dial_rotated;

        match rotation.dir {
            Dir::L => {
                position = ((position - rotation.val) % DIAL_LEN + DIAL_LEN) % DIAL_LEN;
                if prev_position - delta_pos <= 0 && prev_position != 0 {
                    password += 1;
                }
            }
            Dir::R => {
                position = (position + rotation.val) % DIAL_LEN;
                if prev_position + delta_pos >= 100 {
                    password += 1;
                }
            }
        }
    }

    password
}

fn main() {
    let file = File::open("input.txt").expect("Cannot open input file");
    let content = io::read_to_string(file).expect("Cannot covert file to string");

    let rotations: Vec<Rotation> = content.lines()
        .map(|s| Rotation::from_str(s))
        .collect();

    println!("Answer: {}", find_password_part_2(&rotations));
}
