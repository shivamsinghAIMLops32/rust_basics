fn main() {
    println!("Hello, world!");
    let result = add(6, 9);
    println!("The sum is: {}", result); 
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}