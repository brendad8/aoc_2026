
use std::fs;

fn main() {

    let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    let mut instructions: usize = 0;

    for barcode in input.lines() {

        println!("barcode = {barcode}");

        let mut sub = String::new();
        for c in barcode.chars() {
            if sub.len() == 0 && c != '?' {
                sub.push(c);
            } else if sub.len() > 0 {
                sub.push(c);
            }
        }

        let sub = sub.trim_end_matches('?');

        if sub.len() <= 1 {
            println!("    sub = {sub}");
            instructions += 1;
        } else {

           // if no ? then find smallest repeating sub
           //
           // else rotate and match with original barcode to fill in???
           let mut bytes = sub.as_bytes().to_vec();

           for i in 0..bytes.len() {
               bytes.rotate_left(1);
               println!("    sub r{i} = {}", std::str::from_utf8(&bytes).unwrap());
           }
        }
        print!("\n");
    }

    println!("instructions = {instructions}\n");
}
