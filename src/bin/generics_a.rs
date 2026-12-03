//generische Funktion
use std::fmt::Display;
fn func1<T>(wert: T) -> T {
    wert
}   
// Generische Funktion mit einer Anforderung an T
fn func2<T: Display>(wert: T) -> String {
    format!("Wert: {}", wert)
}

fn main() {
let zahl = func1(42);       // T ist i32
let text = func1("Hallo");  // T ist &str

print!("{}", func2(zahl));
print!("{}", func2(text));



}