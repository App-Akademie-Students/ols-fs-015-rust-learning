// Rust-Spotlight: Enums
// Enums ermöglichen die Modellierung von Typen, die mehrere mögliche Varianten haben können
// Jede Variante kann optional zugeordnete Daten enthalten

// 1. Basis-Enum: Einfach definierte Varianten
#[derive(Debug)]
enum Direction {
    North,
    South,
    East,
    West,
}

// 2. Enum mit zugeordneten Daten
#[derive(Debug)]
enum Message {
    Quit,                       // Keine Daten
    Move { x: i32, y: i32 },   // Struct-ähnliche Daten
    Write(String),              // Tuple-ähnliche Daten
    ChangeColor(i32, i32, i32), // Multiple Werte
}

// 3. Praktisches Beispiel: Result<T, E> ist selbst ein Enum!
// pub enum Result<T, E> {
//     Ok(T),
//     Err(E),
// }

// 4. Praktisches Beispiel: Option<T> ist selbst ein Enum!
// pub enum Option<T> {
//     Some(T),
//     None,
// }

#[derive(Debug)]
enum FileOperation {
    Read(String),
    Write { filename: String, content: String },
    Delete(String),
}

impl FileOperation {
    fn execute(&self) -> String {
        match self {
            FileOperation::Read(filename) => format!("Lese Datei: {}", filename),
            FileOperation::Write { filename, content } => {
                format!("Schreibe '{}' Bytes in {}", content.len(), filename)
            }
            FileOperation::Delete(filename) => format!("Lösche: {}", filename),
        }
    }
}

fn process_message(msg: Message) {
    match msg {
        Message::Quit => println!("Programm beendet"),
        Message::Move { x, y } => println!("Bewege zu ({}, {})", x, y),
        Message::Write(text) => println!("Nachricht: {}", text),
        Message::ChangeColor(r, g, b) => println!("Farbe: RGB({}, {}, {})", r, g, b),
    }
}

fn process_direction(dir: Direction) -> &'static str {
    match dir {
        Direction::North => "Nach Norden",
        Direction::South => "Nach Süden",
        Direction::East => "Nach Osten",
        Direction::West => "Nach Westen",
    }
}

// Option<T> nutzen
fn divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

// Result<T, E> nutzen
fn parse_number(input: &str) -> Result<i32, String> {
    input
        .parse::<i32>()
        .map_err(|_| format!("'{}' ist keine gültige Zahl", input))
}

fn main() {
    println!("=== ENUMS in Rust ===\n");

    // 1. Basis-Enum
    println!("1. Einfache Enum-Varianten:");
    let dir = Direction::North;
    println!("   Direction: {:?}", dir);
    println!("   Richtung: {}\n", process_direction(dir));

    // 2. Enum mit Daten - Pattern Matching
    println!("2. Enum mit zugeordneten Daten:");
    let msg1 = Message::Quit;
    let msg2 = Message::Move { x: 10, y: 20 };
    let msg3 = Message::Write("Hallo Rust!".to_string());
    let msg4 = Message::ChangeColor(255, 128, 0);

    process_message(msg1);
    process_message(msg2);
    process_message(msg3);
    process_message(msg4);
    println!();

    // 3. FileOperation Beispiel
    println!("3. Praktisches Beispiel - Dateioperationen:");
    let op1 = FileOperation::Read("config.txt".to_string());
    let op2 = FileOperation::Write {
        filename: "output.txt".to_string(),
        content: "Wichtige Daten".to_string(),
    };
    let op3 = FileOperation::Delete("temp.txt".to_string());

    println!("   {}", op1.execute());
    println!("   {}", op2.execute());
    println!("   {}\n", op3.execute());

    // 4. Option<T> nutzen
    println!("4. Option<T> Enum:");
    let result_ok = divide(10, 2);
    let result_none = divide(10, 0);

    match result_ok {
        Some(value) => println!("   10 / 2 = {}", value),
        None => println!("   Division durch 0"),
    }

    match result_none {
        Some(value) => println!("   10 / 0 = {}", value),
        None => println!("   Fehler: Division durch 0 nicht möglich"),
    }

    // 5. Option mit if let
    if let Some(val) = divide(20, 4) {
        println!("   20 / 4 = {}\n", val);
    }

    // 6. Result<T, E> nutzen
    println!("5. Result<T, E> Enum:");
    let valid_number = parse_number("42");
    let invalid_number = parse_number("abc");

    match valid_number {
        Ok(num) => println!("   Geparst: {}", num),
        Err(e) => println!("   Fehler: {}", e),
    }

    match invalid_number {
        Ok(num) => println!("   Geparst: {}", num),
        Err(e) => println!("   Fehler: {}\n", e),
    }

    // 7. Optionen mit Methoden
    println!("6. Option-Methoden:");
    let value = Some(5);
    println!("   Some(5).is_some() = {}", value.is_some());
    println!("   Some(5).is_none() = {}", value.is_none());
    println!("   Some(5).unwrap_or(0) = {}", value.unwrap_or(0));

    let empty: Option<i32> = None;
    println!("   None.is_some() = {}", empty.is_some());
    println!("   None.unwrap_or(10) = {}\n", empty.unwrap_or(10));

    // 8. Result-Methoden
    println!("7. Result-Methoden:");
    let ok_result: Result<i32, String> = Ok(100);
    let err_result: Result<i32, String> = Err("Fehler!".to_string());

    println!("   Ok(100).is_ok() = {}", ok_result.is_ok());
    println!("   Ok(100).is_err() = {}", ok_result.is_err());
    println!("   Err.is_ok() = {}", err_result.is_ok());
    println!("   Err.is_err() = {}\n", err_result.is_err());

    // 9. Chaining mit Result
    println!("8. Result Chaining:");
    let chain_result = parse_number("100")
        .map(|n| n * 2)
        .map(|n| n + 10);
    
    match chain_result {
        Ok(final_value) => println!("   Finale Berechnung: {}", final_value),
        Err(e) => println!("   Fehler in Kette: {}", e),
    }
}
