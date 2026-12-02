// Dieses Beispiel zeigt, wie man einen String ausleiht, ohne seinen Besitz zu übertragen.
// Mit & liest man den String, mit &mut kann man ihn ändern.

pub fn borrowing_1() {
    let name = String::from("Max");
    let referenz = &name;

    println!("Über die Referenz: {referenz}");
    println!("Über den Besitzer: {name}");
}

pub fn borrowing_2() {
    let mut name = String::from("Max");
    let referenz = &mut name;

    referenz.push_str(" Müller");

    println!("Nach der Änderung: {name}");
}

fn main() {
    borrowing_1();
    borrowing_2();
}