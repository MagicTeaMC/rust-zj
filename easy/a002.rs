use std::io;

fn main() {
    let mut num = String::new();

    io::stdin()
        .read_line(&mut num);

    let nums: Vec<&str> = num.split_whitespace().collect();

    let a: i32 = nums[0].parse().unwrap();
    let b: i32 = nums[1].parse().unwrap();
    let sum = a + b;

    println!("{}", sum);
}