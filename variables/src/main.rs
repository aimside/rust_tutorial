const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

fn mut_test() {
    // let x = 5; -> compile error
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");
}

fn shadowing_test() {
    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");
}

fn mut_shadowing_test() {
    let spaces = "   ";
    let spaces = spaces.len();
    println!("The number of spaces is: {spaces}");

    // let mut spaces = "   ";
    // spaces = spaces.len(); -> compile error
}

fn main() {
    println!("Three hours in seconds is: {}", THREE_HOURS_IN_SECONDS);

    mut_test();
    shadowing_test();
    mut_shadowing_test();
}
