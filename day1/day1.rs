
use std::fs;
use std::collections::HashMap;

fn main()
{
    let mut counts: HashMap<i32, usize> = HashMap::new();

    let input = fs::read_to_string("day1_input.txt").unwrap();

    for line in input.lines() 
    {
        let num: i32 = line.parse().unwrap();
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut counts_vec: Vec<(&i32, &usize)> = counts.iter().collect();
    
    counts_vec.sort_by(|a, b| b.1.cmp(a.1)); // sort by count decreasing
    if counts_vec.len() > 2
    {
        let answer = counts_vec[0].0 * counts_vec[1].0 * counts_vec[2].0;
        println!("part 1 answer = {answer}");
    }

    counts_vec.sort_by(|a, b| a.1.cmp(b.1)); // sort by count increasing
    if counts_vec.len() > 2
    {
        let answer = counts_vec[0].0 * counts_vec[1].0 * counts_vec[2].0;
        println!("part 2 answer = {answer}");
    }
}
