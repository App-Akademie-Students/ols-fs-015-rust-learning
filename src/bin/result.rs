// Dieses Beispiel prüft, ob eine Zahl positiv ist, und gibt ein Result zurück.
// Mit match werden die beiden Varianten Ok(T) und Err(E) getrennt behandelt.

fn pruefe_zahl(zahl: i32) -> Result<i32, &'static str> {
    if zahl > 0 {
        Ok(zahl)
    } else {
        Err("Die Zahl muss positiv sein.")
    }
}

fn main() {
    match pruefe_zahl(5) {
        Ok(zahl) => println!("Erfolg: {zahl}"),
        Err(fehler) => println!("Fehler: {fehler}"),
    }
}