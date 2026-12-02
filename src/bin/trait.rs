// Dieses Beispiel definiert mit einem Trait eine gemeinsame Schnittstelle für Begrüßungen.
// Der Typ Person implementiert den Trait und ruft die Methode hallo auf.

trait Begruessbar {
    fn hallo(&self);
}

struct Person;

impl Begruessbar for Person {
    fn hallo(&self) {
        println!("Hallo!");
    }
}

fn main() {
    let person = Person;
    person.hallo();
}