
use std::fs;

fn main() {
    // let input = fs::read_to_string("day3_input.txt").unwrap();
    let input = "#######
#######
#######
#######
#######
#######
#######";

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
            match c {
                b'#' => {
                    let max_square_size = size - i.max(j);
                    for k in 1..max_square_size {
                        if grid[i+k][j] == b'#' &&
                           grid[i][j+k] == b'#' &&
                           grid[i+k][j+k] == b'#' {

                            // let b = (i+k, j);
                            // let c = (i, j+k);
                            // let d = (i+k, j+k);
                            // println!("a = ({i}, {j})");
                            // println!("b = {b:?}");
                            // println!("c = {c:?}");
                            // println!("d = {d:?}\n");

                            num_squares += 1;
                        }

                        //
                        // TODO(bcall): part 2 rotated squares...
                        //
                        
                        // for l in 1..max_square_size {
                        //     if j >= l && i+k+l < height && j+k >= l {
                        //
                        //         if grid[i+l][j+k] == b'#' &&
                        //            grid[i+k][j-l] == b'#' &&
                        //            grid[i+k+l][j+k-l] == b'#' {
                        //             num_squares += 1;
                        //         }
                        //     }
                        // }
                    }
                },
                _ => continue,
            }
        }
    }

    println!("num_squares = {num_squares}");
}
