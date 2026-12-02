// Dieses Beispiel zeigt den Unterschied zwischen Besitzübertragung und Ausleihen.
// Die erneute Nutzung des verschobenen Strings führt zu einem Compilerfehler.
// Beim Ausleihen mit & bleiben die Box und ihre Referenz nutzbar.

pub fn ownership_1() {
    let name = String::from("Max");
    let name2 = name;
    //let name2 = &name; // name wird hier nur referenziert, name ist danach noch gültig
    println!("{}{}", name, name2);
}


pub fn ownership_2() {
    let zahl1 = Box::new(5);
    let zahl2 = &zahl1; // zahl1 wird hier nur referenziert, zahl1 ist danach noch gültig
    println!("zahl1: {}, zahl2: {}", zahl1, zahl2);
}

fn main() {
    ownership_1();
    ownership_2();
 
}