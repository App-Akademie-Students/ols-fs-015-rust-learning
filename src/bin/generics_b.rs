// Rust-Spotlight: Generics (Generische Typen)
// Generics ermöglichen Code, der mit mehreren Typen funktioniert
// Das ermöglicht Code-Wiederverwendung und Type Safety

use std::fmt::Display;

// 1. Generische Funktion: Ein Typ-Parameter
fn print_value<T: Display>(value: T) {
    println!("Wert: {}", value);
}

// 2. Generische Funktion mit mehreren Typ-Parametern
fn pair<T, U>(first: T, second: U) -> String
where
    T: Display,
    U: Display,
{
    format!("({}, {})", first, second)
}

// 3. Generische Struktur
#[derive(Debug)]
struct Container<T> {
    value: T,
}

impl<T> Container<T> {
    fn new(value: T) -> Container<T> {
        Container { value }
    }

    fn get_ref(&self) -> &T {
        &self.value
    }

    fn get_mut(&mut self) -> &mut T {
        &mut self.value
    }

    fn into_value(self) -> T {
        self.value
    }
}

// 4. Generische Struktur mit Bounds
#[derive(Debug)]
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Stack<T> {
        Stack {
            items: Vec::new(),
        }
    }

    fn push(&mut self, item: T) {
        self.items.push(item);
    }

    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    fn len(&self) -> usize {
        self.items.len()
    }
}

// 5. Generische Struktur mit mehreren Typ-Parametern
#[derive(Debug)]
struct Pair<T, U> {
    first: T,
    second: U,
}

impl<T, U> Pair<T, U> {
    fn new(first: T, second: U) -> Pair<T, U> {
        Pair { first, second }
    }

    fn swap(self) -> Pair<U, T> {
        Pair {
            first: self.second,
            second: self.first,
        }
    }
}

// 6. Generische Enum
#[derive(Debug)]
enum Result<T, E> {
    Ok(T),
    Err(E),
}

// 7. Trait Bounds - Nur bestimmte Typen
fn print_sum<T: std::ops::Add<Output = T> + Copy + Display>(a: T, b: T) {
    println!("Summe: {}", a + b);
}

// 8. Trait mit Display Bound
fn compare_and_display<T: Display + PartialOrd>(a: T, b: T) {
    if a < b {
        println!("{} ist kleiner als {}", a, b);
    } else if a > b {
        println!("{} ist größer als {}", a, b);
    } else {
        println!("{} und {} sind gleich", a, b);
    }
}

// 9. Generische Funktion: Größter gemeinsamer Teiler
fn gcd<T: std::cmp::PartialEq + Copy + std::ops::Rem<Output = T> + std::cmp::PartialOrd + Default>(
    mut a: T,
    mut b: T,
) -> T
where
    T: std::cmp::PartialEq + Copy,
{
    while b != T::default() {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}

// 10. Generische Implementierung mit Bounds
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

impl<T: Display> Point<T> {
    fn display(&self) {
        println!("Point({}, {})", self.x, self.y);
    }
}

impl<T: std::ops::Add<Output = T> + Copy> Point<T> {
    fn add(&self, other: &Point<T>) -> Point<T> {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

// 11. Wrapper Pattern für spezialisierte Typen
#[derive(Debug)]
struct Database<T> {
    records: Vec<T>,
}

impl<T: Clone> Database<T> {
    fn new() -> Self {
        Database {
            records: Vec::new(),
        }
    }

    fn add(&mut self, record: T) {
        self.records.push(record);
    }

    fn get(&self, index: usize) -> Option<T> {
        self.records.get(index).map(|r| r.clone())
    }

    fn count(&self) -> usize {
        self.records.len()
    }
}

// 12. Generische Enums mit Impl
impl<T: Display> Container<T> {
    fn print_value(&self) {
        println!("Container enthält: {}", self.value);
    }
}

fn main() {
    println!("=== GENERICS in Rust ===\n");

    // 1. Generische Funktionen mit verschiedenen Typen
    println!("1. Generische Funktionen:");
    print_value(42);
    print_value("Hallo");
    print_value(3.14);
    println!();

    // 2. Mehrere Typ-Parameter
    println!("2. Mehrere Typ-Parameter:");
    println!("   {}", pair(1, "Rust"));
    println!("   {}\n", pair("Alpha", "Beta"));

    // 3. Generische Struktur
    println!("3. Generische Struktur:");
    let int_container = Container::new(42);
    let string_container = Container::new("Rust");

    println!("   Int-Container: {:?}", int_container);
    println!("   String-Container: {:?}\n", string_container);

    // 4. Stack - Generische Implementierung
    println!("4. Generischer Stack:");
    let mut int_stack: Stack<i32> = Stack::new();
    int_stack.push(1);
    int_stack.push(2);
    int_stack.push(3);

    println!("   Stack Länge: {}", int_stack.len());
    println!("   Peek: {:?}", int_stack.peek());
    println!("   Pop: {:?}", int_stack.pop());
    println!("   Pop: {:?}\n", int_stack.pop());

    // 5. Stack mit Strings
    println!("5. Stack mit verschiedenem Typ:");
    let mut string_stack: Stack<String> = Stack::new();
    string_stack.push("First".to_string());
    string_stack.push("Second".to_string());

    println!("   String Stack Länge: {}", string_stack.len());
    println!("   Pop: {:?}\n", string_stack.pop());

    // 6. Pair mit zwei verschiedenen Typen
    println!("6. Pair mit zwei verschiedenen Typen:");
    let pair = Pair::new(42, "Rust");
    println!("   Original: {:?}", pair);

    let swapped = pair.swap();
    println!("   Swapped: {:?}\n", swapped);

    // 7. Trait Bounds - Addieren
    println!("7. Trait Bounds mit Addition:");
    print_sum(5, 3);
    print_sum(2.5, 1.5);
    println!();

    // 8. Vergleiche
    println!("8. Vergleiche mit Trait Bounds:");
    compare_and_display(5, 10);
    compare_and_display("Beta", "Alpha");
    println!();

    // 9. Points mit Operationen
    println!("9. Generische Punkte:");
    let p1 = Point { x: 1, y: 2 };
    let p2 = Point { x: 3, y: 4 };

    p1.display();
    p2.display();

    let sum = p1.add(&p2);
    print!("   Summe: ");
    sum.display();
    println!();

    // 10. Database mit verschiedenen Typen
    println!("10. Generische Datenbank:");
    let mut user_db: Database<String> = Database::new();
    user_db.add("Alice".to_string());
    user_db.add("Bob".to_string());
    user_db.add("Charlie".to_string());

    println!("    Benutzer gespeichert: {}", user_db.count());
    println!("    Benutzer 1: {:?}", user_db.get(1));
    println!();

    // 11. Integer Database
    println!("11. Database mit Integers:");
    let mut number_db: Database<i32> = Database::new();
    number_db.add(100);
    number_db.add(200);
    number_db.add(300);

    println!("    Zahlen gespeichert: {}", number_db.count());
    println!("    Zahl 0: {:?}", number_db.get(0));
    println!();

    // 12. Container mit Print-Methode
    println!("12. Container mit Bounds:");
    let string_container = Container::new("Generische Typen");
    string_container.print_value();
    println!();

    // 13. Wo-Klausel
    println!("13. Generic Function mit Where-Klausel:");
    generic_where_example::<i32>(vec![1, 2, 3, 4, 5]);
    println!();

    // 14. Standard Library Generics
    println!("14. Standard Library Generics:");
    let vec: Vec<i32> = vec![1, 2, 3, 4, 5];
    println!("    Vec: {:?}", vec);
    println!("    Länge: {}", vec.len());

    let option: Option<&i32> = vec.iter().next();
    println!("    First: {:?}\n", option);

    println!("=== Generics Key Points ===");
    println!("✓ Reuse Code mit verschiedenen Typen");
    println!("✓ Type Safety - Fehler zur Compile-Zeit");
    println!("✓ Zero Runtime Overhead (Monomorphization)");
    println!("✓ Trait Bounds kontrollieren welche Typen erlaubt sind");
    println!("✓ Where-Klausel für komplexe Bounds");
}

// 15. Generische Funktion mit Where-Klausel
fn generic_where_example<T>(items: Vec<T>)
where
    T: Display + std::cmp::PartialOrd + Default + Copy,
{
    if items.is_empty() {
        println!("    Vector ist leer");
        return;
    }

    println!("    Items: ");
    for item in items {
        println!("    - {}", item);
    }
}
