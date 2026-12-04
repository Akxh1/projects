fn main() {
    let _x = {let y = 6 ;  y}; // unused variable underscore it so rust doesnt give warnings

    another_function(5);

    labeled_measurements(5,'h');
    
    println!("The value returned form function return_a_value is : {}", return_a_value(100));
}

fn another_function(x: i32) {
    println!("The value of x is: {x}");
}

fn labeled_measurements(value: i32, unit_label: char){
    println!("The measurement is: {value}{unit_label}");
}
fn return_a_value(value: i32) -> i32 {
    value + 5 // return value from function with a calculation
}