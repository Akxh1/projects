fn main() {
    let number  = 7;

    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    multiple_conditions(4);

    using_if_in_a_let_statement();
}

fn multiple_conditions(number : u32){
    // for this can use match branching construct from rust instead of cluttering with too many else ifs 

    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3 or 2");
    }

}

fn using_if_in_a_let_statement(){

    let condition  = true ;
    let number  = if condition {5} else {6};

    println!("The value of number is: {number}");
}

