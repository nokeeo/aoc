use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let args: Vec<String> = env::args().collect();
  let file = File::open(&args[1])?;
  let lines = io::BufReader::new(file).lines();
  //println!("{}", part1(lines));
  println!("{}", part2(lines));
  return Ok(());
}

fn distance(string: &str) -> isize {
  let search = "roygbv";
  let mut distance = 0;
  let mut next_index = 0;
  for c in string.chars() {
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

fn is_empty(map: &HashMap::<char, isize>) -> bool {
  for (_, &v) in map {
    if v > 0 { return false; }
  }
  return true;
}

fn part1(lines: std::io::Lines<io::BufReader<File>>) -> isize {
  for line in lines.map_while(Result::ok) {
    return distance(&line)
  }
  return 0;
}

fn part2(lines: std::io::Lines<io::BufReader<File>>) -> isize {
  for line in lines.map_while(Result::ok) {
    let mut counts = HashMap::<char, isize>::new();
    counts.insert('r', 0);
    counts.insert('o', 0);
    counts.insert('y', 0);
    counts.insert('g', 0);
    counts.insert('b', 0);
    counts.insert('v', 0);
    for c in line.chars() {
      match counts.get_mut(&c) {
        Some(count) => *count += 1,
        _ => {counts.insert(c, 1);},
      }
    }

    let mut new_program = String::from("");
    let search = "roygbv";
    let mut pos: isize = 0;
    while !is_empty(&counts) {
      loop {
        let c = search.chars().nth(pos as usize).unwrap();
        let count_ref = counts.get_mut(&c).unwrap();
        if *count_ref > 0 {
          new_program.push(c);
          *count_ref -= 1;
          break;
        }
        pos = (pos - 1).rem_euclid(search.len() as isize);
      }
    }
    return distance(&new_program);
  }
  return 0;
}
  