fn main() {
    // let name = String::from("ThePaulin");
    let name = "ThePaulin".to_string();
    println!("Hello, world!");
    print_name(name);

    // formatter print
    println!("{} days", 31);

    // positioning variable deliberately
    println!("{0}, this is {1}. {1}, this is {0}", "Alice", "Bob");

    // named arguments
    println!(
        "{subject} {verb} {object}",
        object = "the lazy dog",
        subject = "the quick fox",
        verb = "jumps over"
    );

    println!("Base 10:                      {}", 69420); // 69420
    println!("Base 2 (binary):              {:b}", 69420); // 10000111100101100
    println!("Base 8 (octal):               {:o}", 69420); // 207454
    println!("Base 16 (hexadecimal):        {:x}", 69420); // 10f2c

    // right justify text
    println!("{number:0>5}", number = 1); // 00001
    println!("{number:0<5}", number = 1); // 10000

    println!("{number:0>width$}", number = 1, width = 5); // 00001

    println!("My name is {0}, {1} {0}", "Bond", "James");

    #[allow(dead_code)] // disable `dead_code` which warns against unused code
    struct Structure(i32);

    // This will not compile because `Structure` does not implement
    // fmt::Display.
    // println!("This struct `{}` won't print...", Structure(3));
    // TODO ^ Try uncommenting this line

    let number: f64 = 1.0;
    let width: usize = 5;
    println!("{number:>width$}");
}

fn print_name(name: String) {
    println!("{}", name);
}
