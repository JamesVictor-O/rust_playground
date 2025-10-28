fn main() {

    // integers
    let x: i32 = 42;
    let y: u8 = 255;
    let z = -10; // defaults to i32

    println!("x = {}, y = {}, z = {}", x, y, z);


    //  flooting points
    let pi = 3.14159; // defaults to f64
    let e: f32 = 2.71828;

    println!("pi = {}, e = {}", pi, e);

    // booleans
    let is_rust_fun: bool = true;
    let is_boring = false;

    println!("is_rust_fun = {}, is_boring = {}", is_rust_fun, is_boring);

    // characters
    let letter = 'R';
    let heart = '❤';
    let emoji = '😎';

    println!("letter = {}, heart = {}, emoji = {}", letter, heart, emoji);




    // compound data types
      // tupules
    let person: (&str, i32, bool) = ("Victor", 25, true);

    println!("Name: {}, Age: {}, Active: {}", person.0, person.1, person.2);

    // destructuring
    let (name, age, active) = person;
    println!("Destructured -> {} is {} and active = {}", name, age, active);
  

     // arrays
     let numbers = [1, 2, 3, 4, 5];
    println!("First number = {}", numbers[0]);
    println!("Array length = {}", numbers.len());

     let zeros = [0; 5]; // same as [0, 0, 0, 0, 0]
    println!("zeros = {:?}", zeros);

    // grownable arrays

    let mut v = vec![10, 20, 30];
    v.push(40);
    println!("Vector = {:?}", v);

}