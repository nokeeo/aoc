
use std::env;
use std::fs::File;
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let args: Vec<String> = env::args().collect();
  let file = File::open(&args[1])?;
  let lines = io::BufReader::new(file).lines();
  //println!("{}", part_1(lines));
  println!("{}", part_2(lines));
  return Ok(());
}

fn is_valid(barcode: &str, pattern_length: usize) -> bool {
  let mut match_str = vec!['?'; pattern_length];
  let mut match_index = 0;
  for c in barcode.chars() {
    if c == '?' {}
    else if match_str[match_index] == '?' {
      match_str[match_index] = c;
    } else if match_str[match_index] != c {
      return false;
    }
    match_index = (match_index + 1) % match_str.len();
  }
  return true;
}

fn min_repeating_pattern_len(barcode: &str) -> isize {
  for i in 1..=barcode.len() {
    if is_valid(barcode, i) {
      return i as isize
    }
  }
  return barcode.len() as isize;
}

fn part_1(lines: std::io::Lines<io::BufReader<File>>) -> isize {
  let mut total: isize = 0;
  for line in lines.map_while(Result::ok) {
    total += min_repeating_pattern_len(&line);
  }
  return total;
}

fn part_2(lines: std::io::Lines<io::BufReader<File>>) -> isize {
  let barcode = lines.map_while(Result::ok).collect::<Vec<String>>().join(""); 
  return min_repeating_pattern_len(&barcode);
}
