use std::collections::HashSet;
use std::env;
use std::fs::File;
use std::io::{self, BufRead};

#[derive(Debug)]
enum Op {
  Append(isize),
  Multiply(isize),
  Divide(isize),
  Replace(isize, isize),
  Oct(),
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let args: Vec<String> = env::args().collect();
  let file = File::open(&args[1])?;
  let lines = io::BufReader::new(file).lines();
  println!("{}", part_1(lines));
  return Ok(());
}

fn replace_num(mut haystack: isize, target: isize, replacee: isize) -> isize {
  if haystack == 0 {
    if target == 0 { return replacee; }
    return 0;
  }

  let mut power = 0;
  let mut result = 0;
  while haystack > 0 {
    let mut digit = haystack % 10;
    if digit == target { digit = replacee; }
    result += digit * 10_isize.pow(power);

    haystack /= 10;
    power += 1;
  }
  return result;
}

fn to_octal(mut num: isize) -> isize {
  let mut result = 0;
  let mut power = 0;
  while num > 0 {
    let digit = num % 8;
    result += digit * 10_isize.pow(power);

    num /= 8;
    power += 1;
  }
  return result;
}

fn apply(op: &Op, value: isize) -> isize {
  match op {
    Op::Append(num) => value * 10 + num,
    Op::Multiply(num) => value * num,
    Op::Divide(num) => value / num,
    Op::Replace(target, replacee) => replace_num(value, *target, *replacee),
    Op::Oct() => to_octal(value),
  }
}

fn part_1(lines: std::io::Lines<io::BufReader<File>>) -> isize {
  for line in lines.map_while(Result::ok) {
    let op_strings = line.split(' ');
    let mut ops: Vec<Op> = vec![];
    for op_str in op_strings {
      let chars: Vec<char> = op_str.chars().collect();
      let op = if op_str == "[bksp]" {
        Op::Divide(10)
      } else if op_str == "[oct]" {
        Op::Oct()
      } else if op_str.contains('*') {
        Op::Multiply(chars[2].to_string().parse::<isize>().unwrap())
      } else if op_str.contains('/') {
        Op::Divide(chars[2].to_string().parse::<isize>().unwrap())
      } else if op_str.contains("->") {
        Op::Replace(chars[1].to_string().parse::<isize>().unwrap(), chars[4].to_string().parse::<isize>().unwrap())
      } else {
        Op::Append(chars[1].to_string().parse::<isize>().unwrap())
      };
      ops.push(op);
    }

    // println!("{}", apply(Op::Oct(), 123));
    // println!("{}", apply(Op::Oct(), 173));
    // println!("{}", apply(Op::Replace(0, 2), 0));
    // println!("{}", apply(Op::Replace(0, 3), 1001));


    let mut nums = HashSet::<isize>::new();
    for op1 in &ops {
      let v1 = apply(&op1, 0);
      nums.insert(v1);
      for op2 in &ops {
        let v2 = apply(&op2, v1);
        nums.insert(v2);
        for op3 in &ops {
          let v3 = apply(&op3, v2);
          nums.insert(v3);
        }
      }
    }
    return nums.into_iter().sum();
  }
  return 0;
}
