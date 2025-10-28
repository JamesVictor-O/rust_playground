//  basic functions

fn main() {
    greet();
}

fn greet() {
    println!("Hello, Rust learner!");
}

// functions with parameter
fn say_hello(name: &str) {
    println!("Hello, {}!", name);
}

//  function with return value

fn add(x: i32, y: i32) -> i32 {
    x + y 
}