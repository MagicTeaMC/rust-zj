use std::io;

fn main() {
    let mut num = String::new();

    io::stdin()
        .read_line(&mut num);

    let nums: Vec<&str> = num.split_whitespace().collect();

    let m: i32 = nums[0].parse().unwrap();
    let d: i32 = nums[1].parse().unwrap();
    let s = (m * 2 + d) % 3;
    
    if (s==0) {
        println!("普通");
    } else if (s==1) {
        println!("吉");
    } else {
        println!("大吉");
    }
}