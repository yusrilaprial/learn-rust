mod first;
mod second;
mod third;
mod model;

#[test]
fn test_module() {
    let user: model::User = model::User {
        first_name: String::from("Yusril"),
        last_name: String::from("Aprial"),
        username: String::from("yusrilapril"),
        email: String::from("yusril.aprial@example.com"),
        age: 20,
    };

    user.say_hello("Anton");
}

use first::say_hello as say_hello_first;
use second::say_hello as say_hello_second;

#[test]
fn test_use() {
    say_hello_first();
    say_hello_second();
}

fn main() {
    println!("Hello, world!");

    println!("Hello, yusril!");

    println!("Hello, rust!");
}

#[test]
fn hello_test() {
    println!("Hello, test!");
}

#[test]
fn hello_variable() {
    let name = "yusril";
    println!("Hello, {}!", name);
}

#[test]
fn hello_mutable() {
    let mut name = "yusril";
    println!("Hello, {}!", name);

    name = "rust";
    println!("Hello, {}!", name);
}

#[test]
fn shadowing() {
    let name = "yusril";
    println!("Hello, {}!", name);

    let name = 10;
    println!("Hello, {}!", name);
}

#[test]
fn explicit() {
    let age: u32 = 20;
    println!("{}", age);
}

#[test]
fn number() {
    let a: i8 = 10;
    println!("{}", a);

    let b: f32 = 10.56;
    println!("{}", b);
}

#[test]
fn number_convertion() {
    let a: i8 = 10;
    println!("{}", a);

    let b: i16 = a as i16;
    println!("{}", b);

    let c: i32 =  b as i32;
    println!("{}", c);
}

#[test]
fn numeric_operator() {
    let a = 10;
    let b = 10;
    let c = a + b;
    println!("{}", c);
    let d = a - b;
    println!("{}", d);
    let e = a * b;
    println!("{}", e);
    let f = a / b;
    println!("{}", f);
    let g = a % b;
    println!("{}", g);
}

#[test]
fn augmented_assignment() {
    let mut a = 10;
    println!("{}", a);

    a += 10;
    println!("{}", a);

    a -= 10;
    println!("{}", a);
}

#[test]
fn char_type() {
    let a: char = 'a';
    println!("{}", a);

    let b: char = 'b';
    println!("{}", b);

    let c: char = 'c';
    println!("{}", c);
}

#[test]
fn tuple() {
    let mut data: (i32, f64, char) = (10, 10.5, 'a');
    println!("{:?}", data);

    // let a = data.0;
    // let b = data.1;
    // let c = data.2;

    let (a, b, c) = data;

    println!("{} {} {}", a, b, c);

    data.0 = 20;
    data.1 = 20.5;
    data.2 = 'b';
    println!("{:?}", data);
}

#[test]
fn array() {
    let mut data: [i32; 5] = [10, 20, 30, 40, 50];
    println!("{:?}", data);

    data[0] = 100;
    data[1] = 200;
    data[2] = 300;
    data[3] = 400;
    data[4] = 500;

    println!("{:?}", data);
}

#[test]
fn two_dimensional_array() {
    let mut matrix: [[i32; 3]; 2] = [[10, 20, 30], [40, 50, 60]];
    println!("{:?}", matrix);

    matrix[0][0] = 100;
    matrix[0][1] = 200;
    matrix[0][2] = 300;
    matrix[1][0] = 400;
    matrix[1][1] = 500;
    matrix[1][2] = 600;

    println!("{:?}", matrix);
}

fn function_a() {
    let a = 10;
    let b = String::from("yusril");
    println!("Function A: {} {}", a, b);
}

fn function_b() {
    let a = 20;
    let b = String::from("aprial");
    println!("Function B: {} {}", a, b);
}

#[test]
fn stack_heap() {
    function_a();
    function_b();
}

#[test]
fn string() {
    let name: &str = "   Yusril Aprial   ";
    let trim: &str = name.trim();

    println!("Name: {}", name);
    println!("Trim: {}", trim);

    let mut username: &str = "Reza";
    println!("Username: {}", username);
    username = "Anton";
    println!("Username: {}", username);
}

#[test]
fn string_type() {
    let mut name: String = String::from("M Yusril");
    println!("Name: {}", name);

    name.push_str(" Aprial");
    println!("Name: {}", name);

    let budi: String = name.replace("Yusril", "Budi");
    println!("Name: {}", name);
    println!("Budi: {}", budi);
}

#[test]
fn ownership_rules() {
    // a tidak bisa diakses disini, belum di deklarasikan
    let a = 10; // a bisa diakses disini, sudah di deklarasikan

    { // b tidak bisa diakses disini, belum di deklarasikan
        let b = 20; // b bisa diakses disini, sudah di deklarasikan
        println!("b: {}", b);
    } // scope b selesai, dihapus dari memory, tidak bisa diakses lagi

    println!("a: {}", a);
} // scope a selesai, dihapus dari memory, tidak bisa diakses lagi

#[test]
fn data_copy() {
    let a = 10;
    let mut b = a; // a di copy ke b
    println!("a: {}, b: {}", a, b);
    b = 20; // b diubah, a tidak berubah
    println!("a: {}, b: {}", a, b);
}

#[test]
fn ownership_movement() {
    let a: String = String::from("Yusril");
    let b: String = a; // a di move ke b, a tidak bisa diakses lagi
    println!("b: {}", b);
    // println!("a: {}", a); // error, a tidak bisa diakses lagi
}

#[test]
fn ownership_clone() {
    let a: String = String::from("Yusril");
    let b: String = a.clone(); // a di clone ke b, a bisa diakses lagi
    println!("a: {}, b: {}", a, b);
}

#[test]
fn if_statement() {
    let value = 60;
    if value < 50 {
        println!("Value is less than 50");
    } else if value < 100 {
        println!("Value is less than 100");
    } else {
        println!("Value is greater than or equal to 100");
    }
}

#[test]
fn let_if_statement() {
    let value = 60;
    let result = if value < 50 {
        "Value is less than 50"
    } else if value < 100 {
        "Value is less than 100"
    } else {
        "Value is greater than or equal to 100"
    };
    println!("{}", result);
}

#[test]
fn loop_statement() {
    let mut counter = 0;
    loop {
        counter += 1;

        if counter > 10 {
            break;
        } else if counter % 2 == 0 {
            continue;
        }

        println!("Counter: {}", counter);
    }
}

#[test]
fn loop_return_value() {
    let mut counter = 0;
    let result = loop {
        counter += 1;

        if counter > 10 {
            break counter * 2;
        }
    };

    println!("Result: {}", result);
}

#[test]
fn loop_label() {
    let mut number = 1;
    'outer: loop {
        let mut i = 1;
        loop {
            if number > 10 {
                break 'outer;
            }

            println!("{} x {} = {}", number, i, number * i);
            i += 1;
            if i > 10 {
                break;
            }
        }
        number += 1;
    }
}

#[test]
fn while_statement() {
    let mut counter = 0;
    while counter < 10 {
        counter += 1;
        if counter % 2 == 0 {
            println!("Counter: {}", counter);
        }
    }
}

#[test]
fn array_iteration() {
    let data: [&str; 5] = ["A", "B", "C", "D", "E"];
    let mut i = 0;
    while i < data.len() {
        println!("Data: {}", data[i]);
        i += 1;
    }
}

#[test]
fn for_statement() {
    let data: [&str; 5] = ["A", "B", "C", "D", "E"];
    for value in data {
        println!("Data: {}", value);
    }
}

fn say_hello(name: &str) {
    println!("Hello, {}!", name);
}

#[test]
fn function_parameter() {
    say_hello("Yusril");
    say_hello("Aprial");
}

fn print_number(number: i32) {
    println!("Number: {}", number);
}

fn hi(name: String) {
    println!("Hi, {}!", name);
}

#[test]
fn ownership_function() {
    let number = 10;
    print_number(number); // number di copy ke function, number bisa diakses lagi
    println!("Number: {}", number); // number bisa diakses lagi

    let name = String::from("Yusril");
    hi(name); // name di move ke function, name tidak bisa diakses lagi
    // println!("Name: {}", name); // error, name tidak bisa diakses lagi
}

fn full_name(first_name: &String, last_name: &String) -> String {
    format!("{} {}", first_name, last_name)
}

#[test]
fn test_full_name() {
    let first_name = String::from("Yusril");
    let last_name = String::from("Aprial");
    let full_name = full_name(&first_name, &last_name);
    println!("Full Name: {}", full_name);
    println!("Full Name: {}", first_name);
    println!("Full Name: {}", last_name);
}

fn change_value(value: &mut String) {
    value.push_str(" Test");
}

#[test]
fn test_change_value() {
    let mut name = String::from("Yusril");
    change_value(&mut name);
    println!("Name: {}", name);
}

#[test]
fn slice_reference() {
    let array: [i32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    let slice1: &[i32] = &array[..];
    println!("Slice 1: {:?}", slice1);

    let slice2: &[i32] = &array[0..5];
    println!("Slice 2: {:?}", slice2);

    let slice3: &[i32] = &array[5..];
    println!("Slice 3: {:?}", slice3);
}

#[test]
fn string_slice() {
    let name: String = String::from("Yusril Aprial");

    let first_name: &str = &name[0..6];
    println!("First Name: {}", first_name);

    let last_name: &str = &name[7..];
    println!("Last Name: {}", last_name);
}

struct Person {
    first_name: String,
    middle_name: String,
    last_name: String,
    age: u8,
}

impl Person {
    fn say_hello(&self, name: &str) {
        println!("Hello, {}! My name is {} {}", name, self.first_name, self.last_name);
    }
}

fn print_person(person: &Person) {
    println!("First Name: {}", person.first_name);
    println!("Middle Name: {}", person.middle_name);
    println!("Last Name: {}", person.last_name);
    println!("Age: {}", person.age);
}

#[test]
fn test_struct_person() {
    let first_name: String = String::from("Yusril");
    let middle_name: String = String::from("Aprial");
    let last_name: String = String::from("Saputra");

    let person: Person = Person {
        first_name,
        middle_name,
        last_name,
        age: 20,
    };

    print_person(&person);

    let person2: Person = Person {
        first_name: person.first_name.clone(),
        middle_name: person.middle_name.clone(),
        last_name: person.last_name.clone(),
        ..person
    };

    print_person(&person2);

    println!("{}", person.first_name);
}

#[test]
fn test_struct_person_method() {
    let person: Person = Person {
        first_name: String::from("Yusril"),
        middle_name: String::from("Aprial"),
        last_name: String::from("Saputra"),
        age: 20,
    };

    person.say_hello("Anton");
}

struct GeoPoint(f64, f64);

impl GeoPoint {
    fn new(x: f64, y: f64) -> GeoPoint {
        GeoPoint(x, y)
    }
}

#[test]
fn test_struct_geopoint() {
    let point: GeoPoint = GeoPoint(10.213123, 20.231241);
    println!("Point: ({}, {})", point.0, point.1);
}

#[test]
fn test_asociated_function() {
    let point: GeoPoint = GeoPoint::new(10.213123, 20.231241);
    println!("Point: ({}, {})", point.0, point.1);
}

struct Nothing;

#[test]
fn test_struct_nothing() {
    let _nothing1: Nothing = Nothing;
    let _nothing2: Nothing = Nothing{};
}

enum Level {
    Regular,
    Premium,
    Platinum,
}

#[test]
fn test_enum_level() {
    let _level1: Level = Level::Regular;
    match _level1 {
        Level::Regular => println!("Level: Regular"),
        Level::Premium => println!("Level: Premium"),
        Level::Platinum => println!("Level: Platinum"),
    }
}

enum Payment {
    CreditCard(String),
    BankTransfer(String, String),
    EWallet(String, String),
}

impl Payment {
    fn pay(&self, amount: f64) {
        match self {
            Payment::CreditCard(card_number) => {
                println!("Paying {} with Credit Card {}", amount, card_number);
            }
            Payment::BankTransfer(bank_name, account_number) => {
                println!("Paying {} with Bank Transfer {} {}", amount, bank_name, account_number);
            }
            Payment::EWallet(wallet_name, phone_number) => {
                println!("Paying {} with E-Wallet {} {}", amount, wallet_name, phone_number);
            }
        }
    }
}

#[test]
fn test_enum_payment() {
    let _payment1: Payment = Payment::CreditCard(String::from("1234-5678-9012-3456"));
    _payment1.pay(100000.0);

    let _payment2: Payment = Payment::BankTransfer(String::from("BCA"), String::from("1234567890"));
    _payment2.pay(200000.0);

    let _payment3: Payment = Payment::EWallet(String::from("Gopay"), String::from("081234567890"));
    _payment3.pay(300000.0);
}

#[test]
fn test_match_value() {
    let name = "Eko";
    match name {
        "Yusril" => println!("Hello, Yusril!"),
        "Aprial" => println!("Hello, Aprial!"),
        other => println!("Hello, {}!", other),
    }
}

#[test]
fn test_struct_patterns() {
    let point = GeoPoint(0.0, 20.231241);
    match point {
        GeoPoint(0.0, y) => println!("Point is on the Y axis at {}", y),
        GeoPoint(x, 0.0) => println!("Point is on the X axis at {}", x),
        GeoPoint(x, y) => println!("Point is at ({}, {})", x, y),
    }
}

#[test]
fn test_match_expression() {
    let number = 10;
    let result = match number {
        1 => "One",
        2 => "Two",
        3 => "Three",
        4..=10 => "Between Four and Ten",
        _ => "Greater than Ten",
    };
    println!("Result: {}", result);
}

type Age = u8;
type IdentityNumber = String;

struct Customer {
    name: String,
    age: Age,
    identity_number: IdentityNumber,
}

#[test]
fn test_customer() {
    let customer: Customer = Customer {
        name: String::from("Yusril"),
        age: 20,
        identity_number: String::from("1234567890"),
    };

    println!("Customer Name: {}", customer.name);
    println!("Customer Age: {}", customer.age);
    println!("Customer Identity Number: {}", customer.identity_number);
}

trait CanSayHello {
    fn hello(&self) -> String {
        String::from("Hello, I can say hello!")
    }
    fn say_hello(&self) -> String;
    fn say_hello_to(&self, name: &str) -> String;
}

impl CanSayHello for Person {
    fn say_hello(&self) -> String {
        format!("Hello, my name is {} {}", self.first_name, self.last_name)
    }

    fn say_hello_to(&self, name: &str) -> String {
        format!("Hello {}, my name is {} {}", name, self.first_name, self.last_name)
    }
}

#[test]
fn test_trait_can_say_hello() {
    let person: Person = Person {
        first_name: String::from("Yusril"),
        middle_name: String::from("Aprial"),
        last_name: String::from("Saputra"),
        age: 20,
    };

    println!("{}", person.hello());
    println!("{}", person.say_hello_to("Anton"));
}

struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn get_x(&self) -> &T {
        &self.x
    }

    fn get_y(&self) -> &T {
        &self.y
    }
}

#[test]
fn test_generic_struct() {
    let point1: Point<i32> = Point { x: 10, y: 20 };
    println!("Point 1: ({}, {})", point1.x, point1.y);

    let point2: Point<f64> = Point { x: 10.5, y: 20.5 };
    println!("Point 2: ({}, {})", point2.x, point2.y);

    let point3: Point<String> = Point { x: String::from("10"), y: String::from("20") };
    println!("Point 3: ({}, {})", point3.x, point3.y);
}

fn min<T: PartialOrd>(a: T, b: T) -> T {
    if a < b {
        a
    } else {
        b
    }
}

#[test]
fn test_generic_function() {
    let a: i32 = 10;
    let b: i32 = 20;
    println!("Min of {} and {} is {}", a, b, min::<i32>(a, b));
}

#[test]
fn test_generic_method() {
    let point1: Point<i32> = Point { x: 10, y: 20 };
    println!("Point 1: ({}, {})", point1.get_x(), point1.get_y());

    let point2: Point<f64> = Point { x: 10.5, y: 20.5 };
    println!("Point 2: ({}, {})", point2.get_x(), point2.get_y());

    let point3: Point<String> = Point { x: String::from("10"), y: String::from("20") };
    println!("Point 3: ({}, {})", point3.get_x(), point3.get_y());
}

use core::ops::Add;
use std::collections::VecDeque;

struct Apple {
    quantity: u32,
}

impl Add for Apple {
    type Output = Apple;

    fn add(self, other: Apple) -> Apple {
        Apple {
            quantity: self.quantity + other.quantity,
        }
    }
}

#[test]
fn test_operator_overloading() {
    let apple1: Apple = Apple { quantity: 10 };
    let apple2: Apple = Apple { quantity: 20 };
    let apple3: Apple = apple1 + apple2;
    println!("Total quantity of apples: {}", apple3.quantity);
}

fn double(value: Option<i32>) -> Option<i32> {
    match value {
        Some(v) => Some(v * 2),
        None => None,
    }
}

#[test]
fn test_option() {
    println!("{:?}", double(Some(10)));
    println!("{:?}", double(None));
}

impl PartialEq for Apple {
    fn eq(&self, other: &Self) -> bool {
        self.quantity == other.quantity
    }
}

impl PartialOrd for Apple {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.quantity.partial_cmp(&other.quantity)
    }
}

#[test]
fn test_comparison() {
    let apple1: Apple = Apple { quantity: 10 };
    let apple2: Apple = Apple { quantity: 20 };

    println!("Apple 1 == Apple 2: {}", apple1 == apple2);
    println!("Apple 1 < Apple 2: {}", apple1 < apple2);
    println!("Apple 1 > Apple 2: {}", apple1 > apple2);
}

#[test]
fn test_string_manipulation() {
    let name: String = String::from("Yusril Aprial");
    let upper: String = name.to_uppercase();
    let lower: String = name.to_lowercase();
    let replaced: String = name.replace("Yusril", "Anton");
    println!("Original: {}", name);
    println!("Uppercase: {}", upper);
    println!("Lowercase: {}", lower);
    println!("Replaced: {}", replaced);
    println!("Length: {}", name.len());
    println!("Capacity: {}", name.capacity());
    println!("Is empty: {}", name.is_empty());
}

#[test]
fn test_closure() {
    let add = |a: i32, b: i32| -> i32 { a + b };
    let result = add(10, 20);
    println!("Result: {}", result);

    let multiply = |a: i32, b: i32| a * b;
    let result2 = multiply(10, 20);
    println!("Result2: {}", result2);
}

#[test]
fn test_vector() {
    let mut numbers: Vec<i32> = Vec::new();
    numbers.push(10);
    numbers.push(20);
    numbers.push(30);
    println!("Numbers: {:?}", numbers);

    for number in &numbers {
        println!("Number: {}", number);
    }

    numbers.pop();
    println!("Numbers after pop: {:?}", numbers);
}

#[test]
fn test_vector_deque() {
    let mut numbers: VecDeque<i32> = VecDeque::new();
    numbers.push_back(10);
    numbers.push_back(20);
    numbers.push_back(30);
    println!("Numbers: {:?}", numbers);

    for number in &numbers {
        println!("Number: {}", number);
    }

    numbers.pop_front();
    println!("Numbers after pop_front: {:?}", numbers);
}

#[test]
fn test_linked_list() {
    let mut numbers: std::collections::LinkedList<i32> = std::collections::LinkedList::new();
    numbers.push_back(10);
    numbers.push_back(20);
    numbers.push_back(30);
    println!("Numbers: {:?}", numbers);

    for number in &numbers {
        println!("Number: {}", number);
    }

    numbers.pop_front();
    println!("Numbers after pop_front: {:?}", numbers);
}

#[test]
fn test_hash_map() {
    let mut scores: std::collections::HashMap<String, i32> = std::collections::HashMap::new();

    scores.insert(String::from("Yusril"), 90);
    scores.insert(String::from("Aprial"), 80);
    println!("Scores: {:?}", scores);
    println!("Yusril's score: {}", scores.get("Yusril").unwrap_or(&0));
    println!("Aprial's score: {}", scores.get("Aprial").unwrap_or(&0));
    println!("Total scores: {}", scores.values().sum::<i32>());
    println!("Number of scores: {}", scores.len());

    scores.remove("Yusril");
    println!("Scores after removing Yusril: {:?}", scores);
    println!("Is Yusril in the map? {}", scores.contains_key("Yusril"));
    println!("Is Aprial in the map? {}", scores.contains_key("Aprial"));
}

#[test]
fn test_binary_tree() {
    let mut tree: std::collections::BTreeMap<i32, String> = std::collections::BTreeMap::new();

    tree.insert(3, String::from("Three"));
    tree.insert(1, String::from("One"));
    tree.insert(2, String::from("Two"));
    println!("Tree: {:?}", tree);

    for (key, value) in &tree {
        println!("Key: {}, Value: {}", key, value);
    }

    tree.remove(&2);
    println!("Tree after removing key 2: {:?}", tree);
}

#[test]
fn test_hash_set() {
    let mut set: std::collections::HashSet<i32> = std::collections::HashSet::new();

    set.insert(10);
    set.insert(20);
    set.insert(30);
    println!("Set: {:?}", set);

    for value in &set {
        println!("Value: {}", value);
    }

    set.remove(&20);
    println!("Set after removing 20: {:?}", set);
}

#[test]
fn test_btree_set() {
    let mut set: std::collections::BTreeSet<i32> = std::collections::BTreeSet::new();

    set.insert(10);
    set.insert(20);
    set.insert(30);
    println!("Set: {:?}", set);

    for value in &set {
        println!("Value: {}", value);
    }

    set.remove(&20);
    println!("Set after removing 20: {:?}", set);
}

#[test]
fn test_iterator() {
    let numbers: Vec<i32> = vec![10, 20, 30, 40, 50];

    let mut iter = numbers.iter();

    while let Some(number) = iter.next() {
        println!("Number: {}", number);
    }
}
