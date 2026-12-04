fn main() {
//uncomment and comment to  use the functions you need

    //loop_value_return();
    //while_loop(10000); 
    //disambiguating_with_loop_labels();
    //looping_through_collection();
    //countdown_in_for_loop(10);
    
    twelve_days_of_christmas();
}

fn while_loop(x : u32){
    let mut count = 0;
    while count < x {
        count += 1 ;
        println!("again! {count}");
        
    }
    println!{"looped {count} amount of times"}
}

fn loop_value_return(){
    let mut counter = 0 ;

    let result = loop {
        counter += 1 ; 

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("the result is {result}");
}

fn disambiguating_with_loop_labels() {
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");
}

fn looping_through_collection() {
    let a = [10, 20, 30, 40, 50];

    for element in a {
        println!("the value is: {element}");
    }
}

fn countdown_in_for_loop(x : i32){
    //rev() reverses the range 
    for number in (1..x+1).rev(){
        println!("{number}!");
    }
    println!("LIFTOFF!!!");
}

/// "The Twelve Days of Christmas".
/// The song repeats earlier gifts in reverse order on each subsequent day,
/// starting from the newly introduced gift down to the first day's gift.
pub fn twelve_days_of_christmas() {
    // Ordinal names joined to days 1 through 12.
    let days = [
        "first", "second", "third", "fourth", "fifth", "sixth",
        "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth",
    ];

    // Gifts ordered from day 1 (index 0) to day 12 (index 11).
    // Stored in lowercase so they can be capitalized or prefixed with "And " dynamically.
    let gifts = [
        "a partridge in a pear tree.",
        "two turtle doves",
        "three French hens",
        "four calling birds",
        "five gold rings",
        "six geese a-laying",
        "seven swans a-swimming",
        "eight maids a-milking",
        "nine ladies dancing",
        "ten lords a-leaping",
        "eleven pipers piping",
        "twelve drummers drumming",
    ];

    // Outer loop advances through each of the twelve verses.
    for (day_idx, day_name) in days.iter().enumerate() {
        println!(
            "On the {} day of Christmas, my true love sent to me",
            day_name
        );

        // Inner reverse loop walks backward from today's new gift (day_idx)
        // down to the first gift (0), producing the cumulative tail of each verse.
        for gift_idx in (0..=day_idx).rev() {
            // From day 2 onward, the final line ("a partridge in a pear tree.")
            // is preceded by "And ".
            if gift_idx == 0 && day_idx > 0 {
                println!("And {}", gifts[gift_idx]);
            } else {
                // Capitalize only the first character while keeping the rest of the string intact.
                let mut chars = gifts[gift_idx].chars();
                if let Some(first) = chars.next() {
                    println!("{}{}", first.to_uppercase(), chars.as_str());
                }
            }
        }

        // Blank line separates verses for readability.
        println!();
    }
}
