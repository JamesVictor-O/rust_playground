// basic variables 

fn main() {
    let x = 5;
    println!("x = {}", x);

    //  mutable virables
    let mut y = 10;
    println!("y before change = {}", y);
    y = 15;
    println!("y after change = {}", y);


    // type anotation
    let z: i32 = 42;
    println!("z = {}", z);

    // shadowing 

    let a = 10;
    let a = a + 5; // shadows the previous 'a'
    let a = "now I’m a string!";
    println!("a = {}", a);


    // vairable scope

    let outer = "I’m outside";

    {
        let inner = "I’m inside";
        println!("Inside block: {} and {}", outer, inner);
    }

    // println!("{}", inner); // ❌ error: inner doesn’t exist here
    println!("Outside block: {}", outer);

    // mutable references
     let mut x = 10;
    let y = &mut x;
    *y += 5;
    println!("x = {}", x);
}