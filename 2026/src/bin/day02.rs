use std::env;
use std::fs::File;
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let args: Vec<String> = env::args().collect();
  let file = File::open(&args[1])?;
  let lines = io::BufReader::new(file).lines();
  println!("{}", part1(lines));
  return Ok(());
}

fn part1(lines: std::io::Lines<io::BufReader<File>>) -> isize {
  let search = "roygbv";
  for line in lines.map_while(Result::ok) {
    let mut distance = 0;
    let mut next_index = 0;
    for c in line.chars() {
      loop {
        next_index = (next_index + 1) % search.len();
        distance += 1;
        if search.chars().nth(next_index).unwrap() == c {
          break;
        }
      }
    }
    return distance;
  }
  return 0;
}
  