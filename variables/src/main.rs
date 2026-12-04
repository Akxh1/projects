fn main() {
    let mut x: u8 = 255;
    println!("The value of x is: {x}");
    x += 3; // overflow in release since u8 255
    println!("The value of x is: {x}");

    shadowing();

}

fn shadowing() {
    println!("The star of SHADOWING concept");

    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");
}