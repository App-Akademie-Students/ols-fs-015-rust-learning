// Dieses Beispiel definiert mit macro_rules! ein Begrüßungsmakro.
// Je nach Aufruf verwendet es eine Standardbegrüßung oder setzt einen Ausdruck als Namen ein.

macro_rules! sag_hallo {
    // Fall 1: Aufruf ohne Argumente
    () => {
        println!("Hallo, Welt!");
    };
    // Fall 2: Aufruf mit einem Ausdruck (expr)
    ($name:expr) => {
        println!("Hallo, {}!", $name);
    };
}

fn main() {
    sag_hallo!();         // Erzeugt: println!("Hallo, Welt!");
    sag_hallo!("Rust");   // Erzeugt: println!("Hallo, {}!", "Rust");
}
