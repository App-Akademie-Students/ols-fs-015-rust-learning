// Dieses Beispiel vergleicht ein Array fester Länge, einen Slice als ausgeliehenen Ausschnitt,
// ein Tupel mit unterschiedlichen Typen und einen Vektor, der wachsen kann.

pub fn datenstrukturen_example() {
    // Array: drei Werte desselben Typs
    let zahlen  = [10, 20, 30];
    println!("Erstes Element: {}", zahlen[0]); // 10
 
    // Slice: ein ausgeliehener Ausschnitt des Arrays
    let ausschnitt: &[i32] = &zahlen[1..3];
    println!("Ausschnitt: {ausschnitt:?}"); // [20, 30]
 
    // Tupel: Werte mit unterschiedlichen Typen
    let person: (&str, i32) = ("Micha", 42);
    println!("Name: {}, Alter: {}", person.0, person.1);
 
    // Vec: Liste mit veränderlicher Länge
    let mut zahlen: Vec<i32> = vec![10, 20, 30];
    zahlen.push(40);
    println!("Erstes Element: {}", zahlen[0]); // 10
}

fn main() {
    datenstrukturen_example();
}
