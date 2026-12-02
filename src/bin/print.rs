// Dieses Beispiel zeigt Konsolenausgaben mit print! und println!, also ohne und mit Zeilenumbruch.
// Es formatiert Variablen, Ausdrücke, ein Array zur Debug-Ausgabe und einen Preis mit zwei Nachkommastellen.

fn main() {
    let name = "Max";
    let punkte = 42;
    let zahlen = [10, 20, 30];
    let preis = 12.5;

    print!("Hallo, ");                           // Ohne Zeilenumbruch
    println!("{name}!");                         // Variablenname im Platzhalter
    println!("Punkte: {}", punkte);              // Wert als separates Argument
    println!("Doppelte Punkte: {}", punkte * 2); // Ausdruck als separates Argument
    println!("Zahlen: {zahlen:?}");              // Debug-Ausgabe für das Array
    println!("Preis: {preis:.2} €");             // Zwei Nachkommastellen
}