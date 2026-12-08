
// use std::fs;

fn main() {

    let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    let mut instructions: usize = 0;

    for barcode in input.lines() {

        //println!("barcode = {barcode}");
        let mut pattern: Vec<u8> = barcode.as_bytes().to_vec();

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
                let pat = std::str::from_utf8(&pattern).unwrap();
                println!("          {pat}");
                let filled_pat = std::str::from_utf8(&filled_pattern).unwrap();
                println!("          {filled_pat}\n");
            }

            pattern.rotate_left(1);
        }
        print!("\n");
    }

    instructions += 0;
    println!("\ninstructions = {instructions}\n");
}

