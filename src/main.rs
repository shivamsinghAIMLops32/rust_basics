fn main() {
    println!("Hello, world!");
    let result = add(6, 9);
    println!("The sum is: {}", result); 

    let mut name:String = String::from("shivaji");
    println!("My name is: {}", name);
    name.push_str(" Maharaj");
    println!("My full name is: {}", name);

    // tuple
       let mut person:(String, i32) = (String::from("shivaji"), 1678);
    println!("Name: {}, Year of Birth: {}", person.0, person.1);
    person.0.push_str(" Maharaj");
    println!("Full Name: {}, Year of Birth: {}", person.0, person.1);

    //destructuring a tuple
    let (name, year) = person;
    println!("Destructured Name: {}, Year of Birth: {}", name, year);

    let greeting = greet("john");
    println!("Greeting: {}", greeting);
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn greet(name:&str)->(String) {
    println!("Hello, {}!", name);
    String::from("Greetings, ") + name
}