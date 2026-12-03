// Dieses Beispiel zeigt, wie eine Funktion über einen Slice (&[i32]) auf Zahlen zugreift.
// Dieselbe Funktion summiert einen Ausschnitt eines Arrays oder den gesamten Vektor, ohne die Zahlen zu kopieren.

fn summe(zahlen: &[i32]) -> i32 {
    zahlen.iter().sum()
}

pub fn slices_1() {
    let zahlen = [10, 20, 30, 40];
    let ausschnitt: &[i32] = &zahlen[1..3];

    println!("Ausschnitt: {ausschnitt:?}");
    println!("Summe: {}", summe(ausschnitt));
}

pub fn slices_2() {
    let zahlen = vec![5, 10, 15]; 

    println!("Summe des Vektors: {}", summe(&zahlen));
    println!("Vektor danach: {zahlen:?}");
}

fn main() {
    slices_1();
    slices_2();
}