
// use std::fs;

fn main() {

    let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    // let input = "rgbrgbrgb".as_bytes();
    // let sub = find_shortest_repeating_sequence(input);
    // println!("{}", std::str::from_utf8(sub).unwrap());

    let mut instructions: usize = 0;
    
    for barcode in input.lines() {
    
        //println!("barcode = {barcode}");
        let mut pattern: Vec<u8> = barcode.as_bytes().to_vec();
    
        // let mut min_instructions = 0;
    
        for _ in 0..barcode.len()
        {
            let mut filled_pattern = pattern.clone();
            let mut valid_pattern = true;
    
            for (i, c) in barcode.bytes().enumerate() {
                if c != pattern[i] && (c != b'?' && pattern[i] != b'?') {
                    valid_pattern = false;
                    break;
                } else if pattern[i] == b'?' {
                   filled_pattern[i] = c;
                }
            }
            if valid_pattern {
                // let pat = std::str::from_utf8(&pattern).unwrap();
                // println!("          {pat}");
                // let filled_pat = std::str::from_utf8(&filled_pattern).unwrap();
                // println!("          {filled_pat}\n");
    
                if filled_pattern[0] == filled_pattern[filled_pattern.len()-1] {
                    filled_pattern.pop();
                }

                let try1 = find_shortest_repeating_sequence(&filled_pattern);
                let filled_pat = std::str::from_utf8(&try1).unwrap();
                println!("          {filled_pat}");
            }
    
            pattern.rotate_left(1);
        }
        print!("\n");
    }
    
    instructions += 0;
    println!("\ninstructions = {instructions}\n");
}

fn find_shortest_repeating_sequence(sequence: &[u8]) -> &[u8] {
    for i in 1..sequence.len() {
        let sub = &sequence[0..i];

        if sequence.len() % i == 0 {
            let mut valid_sub = true;
            for j in 0..(sequence.len() / i) - 1 {
                let start = sub.len() + (j * sub.len());
                if sub != &sequence[start..start+sub.len()] {
                    valid_sub = false;
                    break;
                }
            }
            if valid_sub
            {
                return sub;
            }
        }
    }
    return sequence;
}

