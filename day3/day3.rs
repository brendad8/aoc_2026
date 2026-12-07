use std::fs;

fn main() {
    let input = fs::read_to_string("day3_input.txt").unwrap();

    let grid: Vec<Vec<u8>> = input
        .lines()
        .map(|line| line.as_bytes().to_vec())
        .collect();

    let height = grid.len();
    let width = grid[0].len();
    assert!(height == width);

    let size = height;

    let mut num_squares = 0;
    for i in 0..height {
        for j in 0..width {
            let c = grid[i][j];
            if c == b'#' {
                let max_width = size - i.max(j);
                for k in 1..max_width {

                    // look for flat squares
                    if grid[i+k][j] == b'#' &&
                       grid[i][j+k] == b'#' &&
                       grid[i+k][j+k] == b'#' {
                        num_squares += 1;
                    }

                    // look for rotated squares 
                    for l in 1..size {
                        if j >= l && i+k+l < height && i+l < height && j+k < width && j+k >= l {
                            if grid[i+l][j+k] == b'#' &&
                               grid[i+k][j-l] == b'#' &&
                               grid[i+k+l][j+k-l] == b'#' {
                                num_squares += 1;
                            }
                        }
                    }

                } // end for valid square widths

            } // end if tree
              
        } // end columns
          
    } // end rows

    println!("num_squares = {num_squares}");
}
