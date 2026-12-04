use array2d::Array2D;
use std::env;
use std::fs::File;
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let args: Vec<String> = env::args().collect();
  println!("{}", part1(&args[1]));
  return Ok(());
}

fn part1(filename: &str) -> isize {
  let mut file = File::open(filename).expect("File required");
  let mut reader = io::BufReader::new(file);
  let size = get_grid_size(reader);
  let mut grid = Array2D::filled_with('.', size.0, size.1);

  file = File::open(filename).expect("File required");
  reader = io::BufReader::new(file);
  let mut row = 0;
  for line in reader.lines().map_while(Result::ok) {
    let mut col = 0;
    for c in line.chars() {
      grid[(row, col)] = c;
      col += 1;
    }
    row += 1;
  }

  let mut square_count = 0;
  for square_size in 1..std::cmp::max(size.0, size.1) {
    for (y, row) in grid.rows_iter().enumerate() {
      let max_y = y + square_size;
      if max_y >= size.1 { break; }

      for (x, v) in row.enumerate() {
        let max_x = x + square_size;
        if max_x >= size.0 {
          break;
        }

        if grid[(y, x)] == '#' && grid[(y, max_x)] == '#' && grid[(max_y, x)] == '#' && grid[(max_y, max_x)] == '#' {
          square_count += 1;
        }
      }
    }
  }

  return square_count;
}

fn get_grid_size(reader: io::BufReader<File>) -> (usize, usize) {
  let mut width = 0;
  let mut height = 0;
  for line in reader.lines().map_while(Result::ok) {
    width = line.len();
    height += 1; 
  }
  return (width, height);
}
