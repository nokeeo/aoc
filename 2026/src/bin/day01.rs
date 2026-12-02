use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let args: Vec<String> = env::args().collect();
 let file = File::open(&args[1])?;
  let lines = io::BufReader::new(file).lines();
  // println!("{}", part1(lines));
  println!("{}", part2(lines));
  return Ok(());
}

fn part1(lines: std::io::Lines<io::BufReader<File>>) -> isize {
  let mut counts = HashMap::<String, isize>::new();
  for line in lines.map_while(Result::ok) {
    match counts.get_mut(&line) {
      Some(count) => *count += 1,
      _ => {counts.insert(line, 1);},
    }
  }
  
  let mut max = Vec::<(&str, isize)>::new();
  for (num, &count) in counts.iter() {
    let mut remove_last = false;
    if max.len() < 3 {
      max.push((num, count));
    } else if max[0].1 < count {
      max.push((num, count));
      remove_last = true;
    } else if max[max.len() - 1].1 < count {
      max.push((num, count));
      remove_last = true;
    }

    max.sort_by(|a, b| b.1.cmp(&a.1));

    if remove_last {
      max.pop();
    }
  }

  let mut result = 1;
  for (num, _) in max {
    println!("{}", num);
    result *= num.parse::<isize>().unwrap();
  }
  return result;
}

fn part2(lines: std::io::Lines<io::BufReader<File>>) -> isize {
  let mut counts = HashMap::<String, isize>::new();
  for line in lines.map_while(Result::ok) {
    match counts.get_mut(&line) {
      Some(count) => *count += 1,
      _ => {counts.insert(line, 1);},
    }
  }
  
  let mut min = Vec::<(&str, isize)>::new();
  for (num, &count) in counts.iter() {
    let mut remove_last = false;
    if min.len() < 3 {
      min.push((num, count));
    } else if min[0].1 > count {
      min.push((num, count));
      remove_last = true;
    } else if min[min.len() - 1].1 > count {
      min.push((num, count));
      remove_last = true;
    }

    min.sort_by(|a, b| a.1.cmp(&b.1));

    if remove_last {
      min.pop();
    }
  }

  let mut result = 1;
  for (num, _) in min {
    println!("{}", num);
    result *= num.parse::<isize>().unwrap();
  }
  return result;
}