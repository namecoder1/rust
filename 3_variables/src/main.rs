fn main() {
    mut_vars();
    shadowed_vars();
    scalar_datatypes();
    compound_types();
    functions();
    control_flow();   
    loops();
    while_loops();
    for_loops();

    // Line comments

    /*
        Block comments
    */
}

fn mut_vars() {
    // Create a mutable variable adding 'mut'
    let mut x = 5;
    println!("The value of x is: {}", x);
    // Now we can reassing to it
    x = 6;
    println!("The value of x is: {}", x);
    
    // We can also create constants (cant be mutable)
    const SUBSCRIBER_COUNT: u32 = 18_000;

    println!("The value of const is: {}", SUBSCRIBER_COUNT);
}

fn shadowed_vars() {
    // Create a shadowed variable adding re-declaring it
    let x = 5;
    println!("The value of x is: {}", x);
    // Now we can reassing to it
    let x = "six";
    println!("The value of x is: {}", x);
}

fn scalar_datatypes() {
    // We have 4 main scalar datatypes (represent a single value):
    // Integers, Floating-point numbers, Booleans, Character

    // Integers
    let a = 98_223; // Decimal
    let b = 0xff; // Hex
    let c = 0o77; // Octal
    let d = 0b1111_0000; // Binary
    let e = b'A'; // Byte (u8 only)
    println!("A is: {}", a);
    println!("B is: {}", b);
    println!("C is: {}", c);
    println!("D is: {}", d);
    println!("E is: {}", e);

    // Using usigned integeres may be tricky (try to set to >255)
    let f: u8 = 255;
    println!("F is: {}", f);

    // Floating-point numbers
    let f = 2.0;
    println!("F is: {}", f);
    let g: f32 = 3.0;
    println!("G is: {}", g);

    let sum = 5 + 10; // Addition
    println!("sum is: {}", sum);
    let difference = 95.5 - 5.3; // Difference
    println!("difference is: {}", difference);
    let product = 4 * 30; // Product
    println!("product is: {}", product);
    let quotient = 56.7 / 32.2; // Quotient
    println!("quotient is: {}", quotient);
    let remainder = 43 % 5; // Reminder
    println!("remainder is: {}", remainder);

    // Booleans
    let t = true;
    println!("t is: {}", t);
    let f = false;
    println!("f is: {}", f);

    // Character
    let char_single = 'z';
    println!("char_single is: {}", char_single);
    let char_double = "z";
    println!("char_double is: {}", char_double);
    let emoji = "✅";
    println!("emoji is: {}", emoji);
}

fn compound_types() {
    // Types that represent a group of values
    // Tuple, Arrays

    // Tuple (comma separated list)
    let tup = ("Let's Get Rusty!", 100_000);
    let (channel, sub_count) = tup; // Destructuring a tuple
    println!("channel is: {} {}", channel, sub_count);

    let channel = tup.0; // Destructuring a tuple
    println!("channel is: {}", channel);
    let sub_count = tup.1; // Destructuring a tuple
    println!("sub_count is: {}", sub_count);

    // Arrays
    let error_codes = [200, 404, 500];
    let not_found = error_codes[1]; // Destructuring an array
    println!("not_found is: {}", not_found);

    let byte = [0; 8]; // Creating an array with 8 values all set to 0
    println!("byte is: {}", byte[1]);
}   

fn functions() {
    let sum = my_function(40, 33);
    println!("The sum is: {}", sum);

    fn my_function(x: i32, y: i32) -> i32 {
        println!("The value of x is: {}", x);
        println!("The value of y is: {}", y);
        y + x // If we omit the semicolon it acts as a return statement
    }
}

fn control_flow() {
    let number = 5;

    if number > 5 {
        println!("first condition was true")
    } else if number < 2 {
        println!("second condition was true")
    } else {
        println!("third condition was true")
    }
    
    let condition = true;
    let number = if condition { 4 } else { 2 };
    println!("The number is: {}", number);
}

fn loops() {
    let mut counter = 0;
    let result = loop {
        counter += 1;

        if counter >= 10 {
            break counter
        }
    };

    println!("The result is {}", result)
}

fn while_loops() {
    let mut number = 3;

    while number != 0 {
        println!("{}!", number);

        number -= 1;
    }

    println!("LIFTOFF!!!")
}

fn for_loops() {
    let a = [10, 20, 30, 40, 50];

    for element in a.iter() {
        println!("The value is: {}", element)
    }

    for number in 1..4 {
        println!("{}!", number);
    }
}