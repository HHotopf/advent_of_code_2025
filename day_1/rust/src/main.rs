use std::env;
use std::fs;
use std::str::FromStr;
use regex::Regex;
use std::time::Instant;

const CONTROL_REGEX: &str = "^(?<direction>L|R)(?<clicks>[0-9]*)";
const DIAL_MAX: i32 = 100;
const DIAL_START: i32 = 50;

fn main() {
    let start = Instant::now();
    let args: Vec<String> = env::args().collect();
    let mut dial = DIAL_START;
    let mut zero_count = 0;
    let reg: Regex = Regex::from_str(CONTROL_REGEX).unwrap();
    let input_file: String = fs::read_to_string(&args[1]).expect("File not found!");

    let controls = input_file.split("\n");

    for control in controls {
        if !control.is_empty() {
            // println!("Running: {}", control);
            let caps = reg.captures(&control).unwrap();

            let d = caps["direction"].to_string();
            let c = caps["clicks"].parse::<i32>().unwrap();

            if d.eq("L"){
                // println!("({} - {}) % {}", &dial, &c, DIAL_MAX);
                dial = (&dial - &c) % DIAL_MAX;
            }
            else if d.eq("R"){
                // println!("({} + {}) % {}", &dial, &c, DIAL_MAX);
                dial = (&dial + &c) % DIAL_MAX;
            }

            // println!("{}", dial);

            if dial.eq(&0) {
                zero_count += 1;
                // println!("{}", zero_count);
            }
        }
    }

    println!("Password: {}", zero_count);
    println!("Time to run: {}", start.elapsed().as_millis());
}
