// Rust-Spotlight: Closures
// Closures sind anonyme Funktionen, die ihre Umgebung "einfangen" können
// Sie sind flexible als reguläre Funktionen und ermöglichen funktionale Programmierung

// 1. Einfachste Closure - ohne Umgebung zu erfassen
fn simple_closures() {
    let add = |a, b| a + b;
    println!("5 + 3 = {}", add(5, 3));

    // Mit Typ-Annotationen
    let multiply = |x: i32, y: i32| -> i32 { x * y };
    println!("4 * 7 = {}", multiply(4, 7));
}

// 2. Capturing: Immutable Borrow (kopieren)
fn capture_immutable() {
    let x = 42;
    let y = "Rust";

    let print_values = || {
        println!("x = {}, y = {}", x, y);
    };

    print_values();
    print_values();

    println!("Nach Closure: x = {}, y = {}", x, y);
}

// 3. Capturing: Mutable Borrow
fn capture_mutable() {
    let mut counter = 0;

    let mut increment = || {
        counter += 1;
    };

    increment();
    increment();
    increment();

    println!("Counter nach 3x increment: {}", counter);
}

// 4. Capturing: Move (Ownership übernehmen)
fn capture_move() {
    let vector = vec![1, 2, 3, 4, 5];

    let take_ownership = move || {
        println!("Vector Länge: {}", vector.len());
        println!("Vector: {:?}", vector);
    };

    take_ownership();
    // Das funktioniert NICHT (Compiler Error):
    // println!("Vector: {:?}", vector);  // vector ist bereits moved!
}

// 5. Fn Trait - kann nur immutable borrows machen
fn use_fn<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(x)
}

// 6. FnMut Trait - kann mutable borrows machen
fn use_fn_mut<F: FnMut(i32)>(mut f: F, values: &[i32]) {
    for &v in values {
        f(v);
    }
}

// 7. FnOnce Trait - nimmt Ownership, kann nur einmal aufgerufen werden
fn use_fn_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

// 8. Praktisches Beispiel: Filter mit Closure
fn filter_numbers() {
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    let evens: Vec<i32> = numbers.iter().filter(|n| *n % 2 == 0).map(|n| *n).collect();

    println!("Gerade Zahlen: {:?}", evens);
}

// 9. Praktisches Beispiel: Map mit Closure
fn map_values() {
    let numbers = vec![1, 2, 3, 4, 5];

    let doubled: Vec<i32> = numbers.iter().map(|n| n * 2).collect();
    println!("Verdoppelt: {:?}", doubled);
}

// 10. Praktisches Beispiel: Fold (Reduce) mit Closure
fn fold_values() {
    let numbers = vec![1, 2, 3, 4, 5];

    let sum = numbers.iter().fold(0, |acc, n| acc + n);
    println!("Summe: {}", sum);

    let product = numbers.iter().fold(1, |acc, n| acc * n);
    println!("Produkt: {}", product);
}

// 11. Closures in Strukturen speichern
#[derive(Debug)]
struct Operation<F>
where
    F: Fn(i32, i32) -> i32,
{
    func: F,
    name: String,
}

impl<F> Operation<F>
where
    F: Fn(i32, i32) -> i32,
{
    fn execute(&self, a: i32, b: i32) -> i32 {
        (self.func)(a, b)
    }
}

// 12. Callback Pattern
fn process_with_callback<F: Fn(i32) -> i32>(values: &[i32], callback: F) -> Vec<i32> {
    values.iter().map(|&v| callback(v)).collect()
}

// 13. Higher Order Function - Closure zurückgeben
fn create_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |x| x * factor
}

// 14. Capturing Variationen
fn capturing_examples() {
    let name = "Alice";
    let mut age = 25;
    let items = vec!["Rust", "Kotlin", "Go"];

    // Immutable borrow
    let greet = || {
        println!("Hallo, ich bin {}", name);
    };
    greet();
    println!("Name ist noch verfügbar: {}", name);

    // Mutable borrow
    let mut have_birthday = || {
        age += 1;
        println!("Ich bin jetzt {} Jahre alt", age);
    };
    have_birthday();
    println!("Age nach Closure: {}", age);

    // Move
    let print_items = move || {
        println!("Meine Sprachen: {:?}", items);
    };
    print_items();
    // Das funktioniert nicht: println!("{:?}", items);
}

// 15. Closures in Vec speichern (mit Box)
fn vec_of_closures() {
    let operations: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|x| x + 10),
        Box::new(|x| x * 2),
        Box::new(|x| x * x),
    ];

    let value = 5;
    println!("Wert: {}", value);
    for (i, op) in operations.iter().enumerate() {
        println!("  Operation {}: {}", i, op(value));
    }
}

// 16. FnOnce Beispiel - Closure verbraucht seine Umgebung
fn consume_string() {
    let message = String::from("Wichtige Nachricht");

    let consume = move || {
        println!("Verbrauche: {}", message);
        // message wird hier verbraucht!
    };

    consume();
    // Das funktioniert nicht:
    // consume();  // FnOnce kann nur einmal aufgerufen werden!
}

// 17. Trait Object mit Fn Trait
fn apply_operations(x: i32) {
    let operations: Vec<Box<dyn Fn(i32) -> String>> = vec![
        Box::new(|n| format!("Verdoppelt: {}", n * 2)),
        Box::new(|n| format!("Quadrat: {}", n * n)),
        Box::new(|n| format!("Plus 100: {}", n + 100)),
    ];

    for op in operations {
        println!("  {}", op(x));
    }
}

fn main() {
    println!("=== CLOSURES in Rust ===\n");

    // 1. Einfache Closures
    println!("1. Einfache Closures:");
    simple_closures();
    println!();

    // 2. Capturing - Immutable
    println!("2. Capturing - Immutable Borrow:");
    capture_immutable();
    println!();

    // 3. Capturing - Mutable
    println!("3. Capturing - Mutable Borrow:");
    capture_mutable();
    println!();

    // 4. Capturing - Move
    println!("4. Capturing - Move:");
    capture_move();
    println!();

    // 5. Fn Trait - Immutable
    println!("5. Fn Trait (Immutable):");
    let square = |x| x * x;
    let result = use_fn(square, 5);
    println!("   Quadrat von 5: {}", result);
    println!();

    // 6. FnMut Trait - Mutable
    println!("6. FnMut Trait (Mutable):");
    let mut sum = 0;
    let add_to_sum = |n| {
        sum += n;
        println!("   Addiere {} -> Summe = {}", n, sum);
    };
    use_fn_mut(add_to_sum, &[1, 2, 3, 4, 5]);
    println!();

    // 7. FnOnce Trait - Verbrauchend
    println!("7. FnOnce Trait (Verbrauchend):");
    let create_message = || {
        let msg = String::from("Eine Nachricht");
        format!("Erstellt: {}", msg)
    };
    let result = use_fn_once(create_message);
    println!("   {}", result);
    println!();

    // 8. Filter
    println!("8. Filter mit Closure:");
    filter_numbers();
    println!();

    // 9. Map
    println!("9. Map mit Closure:");
    map_values();
    println!();

    // 10. Fold
    println!("10. Fold (Reduce) mit Closure:");
    fold_values();
    println!();

    // 11. Closures in Strukturen
    println!("11. Closure in Struktur gespeichert:");
    let add_op = Operation {
        func: |a, b| a + b,
        name: "Addition".to_string(),
    };
    let mul_op = Operation {
        func: |a, b| a * b,
        name: "Multiplikation".to_string(),
    };

    println!("   {}: 10 + 20 = {}", add_op.name, add_op.execute(10, 20));
    println!("   {}: 10 * 20 = {}", mul_op.name, mul_op.execute(10, 20));
    println!();

    // 12. Callback Pattern
    println!("12. Callback Pattern:");
    let numbers = vec![1, 2, 3, 4, 5];
    let squared = process_with_callback(&numbers, |x| x * x);
    println!("   Original: {:?}", numbers);
    println!("   Quadriert: {:?}", squared);
    println!();

    // 13. Higher Order Function
    println!("13. Higher Order Function - Factory:");
    let times_three = create_multiplier(3);
    let times_five = create_multiplier(5);

    println!("   10 * 3 = {}", times_three(10));
    println!("   10 * 5 = {}", times_five(10));
    println!();

    // 14. Capturing Variationen
    println!("14. Verschiedene Capturing-Muster:");
    capturing_examples();
    println!();

    // 15. Vec von Closures
    println!("15. Vec von Closures (Trait Objects):");
    vec_of_closures();
    println!();

    // 16. FnOnce Verbrauch
    println!("16. FnOnce - Einmaliger Aufruf:");
    consume_string();
    println!();

    // 17. Trait Objects mit komplexer Logik
    println!("17. Trait Objects mit verschiedenen Operationen:");
    apply_operations(10);
    println!();

    // 18. Iterator Chaining
    println!("18. Iterator Chaining mit Closures:");
    let result = vec![1, 2, 3, 4, 5]
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * n)
        .fold(0, |acc, n| acc + n);
    println!("   Summe der Quadrate gerader Zahlen: {}", result);
    println!();

    // 19. Closure mit mehreren Statements
    println!("19. Closure mit mehreren Statements:");
    let calculate = |x: i32, y: i32| -> i32 {
        let temp = x + y;
        temp * temp
    };
    println!("   (5 + 3)² = {}", calculate(5, 3));
    println!();

    // 20. Praktisches Beispiel: Validation
    println!("20. Praktisches Beispiel - Validierung:");
    
    let min_length = |s: &str| -> bool { s.len() >= 3 };
    let contains_number = |s: &str| -> bool { s.chars().any(|c| c.is_numeric()) };
    
    let password = "Rust2024";
    
    println!("   Passwort: '{}'", password);
    println!("   Länge >= 3: {}", min_length(password));
    println!("   Enthält Zahl: {}", contains_number(password));
    println!();

    // 21. Praktisches Beispiel: Sortieren mit einer Closure
    println!("21. Praktisches Beispiel - Sortieren:");
    let mut products = vec![("Tastatur", 79), ("Maus", 39), ("Monitor", 249)];
    products.sort_by_key(|product| product.1);
    println!("   Nach Preis sortiert: {:?}", products);
    println!();

    println!("=== Closure Traits Summary ===");
    println!("Fn:     Immutable Borrow - kann mehrmals aufgerufen werden");
    println!("FnMut:  Mutable Borrow   - kann mehrmals aufgerufen werden");
    println!("FnOnce: Ownership Move   - kann nur einmal aufgerufen werden");
    println!("\nClosures erfassen Variablen automatisch:");
    println!("- Immutable borrow (Standard)");
    println!("- Mutable borrow (wenn nötig)");
    println!("- Move (mit 'move' Keyword)");
}
