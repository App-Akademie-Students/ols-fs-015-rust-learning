//Option<T> ist in Rust ein Typ für einen möglicherweise vorhandenen Wert.
// Option<T> kann entweder Some(T) sein, was einen vorhandenen Wert darstellt, oder None, was das Fehlen eines Wertes darstellt.
// T gibt an, welchen Typ der Wert hat, falls er vorhanden ist.

fn main() {
    let zahlen = vec![10, 20, 30];
    let ergebnis = zahlen.get(1); 

    match ergebnis {
        Some(zahl) => println!("Gefunden: {zahl}"),
        None => println!("An dieser Position steht keine Zahl."),
    }
}
