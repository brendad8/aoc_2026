
use std::fs;
use std::collections::HashMap;
use std::sync::LazyLock;


fn main() {

    //********************************
    //     PART 1
    //********************************
    
    let input = fs::read_to_string("day2_input.txt").unwrap();
    let dist = calculate_distance(&input);
    println!("dist = {dist}");
    
    //********************************
    //     PART 2
    //********************************
 
    let input_new = optimize_program(&input);
    let dist = calculate_distance(&input_new);
    println!("dist = {dist}");
}

fn calculate_distance(input: &str) -> usize {

    let mut dist: usize = 0;
    let mut current = b'r';
    let program = input.as_bytes();

    for jump in program.iter().copied()
    {
        let Some(d) = DISTANCE_TABLE.get(&(current, jump)) else {
            break;
        };

        dist += d;
        current = jump;
    }
    return dist;
}

fn optimize_program(input: &str) -> String {
    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_unstable_by_key(|c| match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
         _  => 6,
    });

    chars.into_iter().collect()
}

static DISTANCE_TABLE: LazyLock<HashMap<&'static (u8, u8), usize>> = LazyLock::new(|| {
    let mut map = HashMap::new();

    map.insert(&(b'r', b'r'), 6);
    map.insert(&(b'r', b'o'), 1);
    map.insert(&(b'r', b'y'), 2);
    map.insert(&(b'r', b'g'), 3);
    map.insert(&(b'r', b'b'), 4);
    map.insert(&(b'r', b'v'), 5);

    map.insert(&(b'o', b'o'), 6);
    map.insert(&(b'o', b'y'), 1);
    map.insert(&(b'o', b'g'), 2);
    map.insert(&(b'o', b'b'), 3);
    map.insert(&(b'o', b'v'), 4);
    map.insert(&(b'o', b'r'), 5);

    map.insert(&(b'y', b'y'), 6);
    map.insert(&(b'y', b'g'), 1);
    map.insert(&(b'y', b'b'), 2);
    map.insert(&(b'y', b'v'), 3);
    map.insert(&(b'y', b'r'), 4);
    map.insert(&(b'y', b'o'), 5);

    map.insert(&(b'g', b'g'), 6);
    map.insert(&(b'g', b'b'), 1);
    map.insert(&(b'g', b'v'), 2);
    map.insert(&(b'g', b'r'), 3);
    map.insert(&(b'g', b'o'), 4);
    map.insert(&(b'g', b'y'), 5);

    map.insert(&(b'b', b'b'), 6);
    map.insert(&(b'b', b'v'), 1);
    map.insert(&(b'b', b'r'), 2);
    map.insert(&(b'b', b'o'), 3);
    map.insert(&(b'b', b'y'), 4);
    map.insert(&(b'b', b'g'), 5);

    map.insert(&(b'v', b'v'), 6);
    map.insert(&(b'v', b'r'), 1);
    map.insert(&(b'v', b'o'), 2);
    map.insert(&(b'v', b'y'), 3);
    map.insert(&(b'v', b'g'), 4);
    map.insert(&(b'v', b'b'), 5);

    map
});
