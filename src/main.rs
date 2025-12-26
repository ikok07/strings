use std::io;

fn make_money(money: &mut String) {
    money.push_str("$$$");
}

fn trim_and_capitalize(str: &str) -> String {
    return String::from(str.trim()).to_uppercase();
}

fn elements(str: &str) -> Vec<&str> {
    return str.split("!").collect();
}

fn get_identity() -> String {
    let mut first_name = String::new();
    let mut last_name = String::new();
    println!("Enter first name:");
    if  io::stdin().read_line(&mut first_name).is_err() {
        panic!("Failed to collect first name!");
    }

    println!("Enter last name:");
    if  io::stdin().read_line(&mut last_name).is_err() {
        panic!("Failed to collect last name!");
    }

    return format!("{} {}", first_name.trim(), last_name.trim());
}

fn main() {
    let mut money = String::from("   Much money!");
    make_money(&mut money);
    println!("{money}");

    money = trim_and_capitalize(&money);
    println!("{money}");

    println!("{:?}", elements(&money));

    let name = get_identity();
    println!("{name}");
}
