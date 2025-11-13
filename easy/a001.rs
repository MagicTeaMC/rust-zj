use std::io;

fn main() {

    let mut name = String::new();

    io::stdin().read_line(&mut name);
    
    println!("hello, {}", name.trim());
}