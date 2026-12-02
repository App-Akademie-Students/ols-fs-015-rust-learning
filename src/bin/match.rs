// Dieses Beispiel verwendet match, um eine Zahl mit mehreren Mustern zu vergleichen.
// Das Muster _ fängt alle übrigen Zahlen ab.

fn main() {
    let zahl = 2;

    match zahl {
        1 => println!("Eins"),
        2 => println!("Zwei"),
        3 => println!("Drei"),
        _ => println!("Andere Zahl"),
    }
}