// Dieses Beispiel modelliert eine Aufgabe mit Titel und Erledigungsstatus als Struct.
// Es zeigt die direkte Initialisierung und die Funktion new sowie Methoden zum Anzeigen und Abschließen.

struct Aufgabe {
    titel: String,
    erledigt: bool,
}

impl Aufgabe {
    fn new(titel: &str) -> Self {
        Self {
            titel: String::from(titel),
            erledigt: false,
        }
    }

    fn anzeigen(&self) {
        println!("{} | erledigt: {}", self.titel, self.erledigt);
    }

    fn abschliessen(&mut self) {
        self.erledigt = true;
    }
}

pub fn structs_1() {
    let aufgabe = Aufgabe {
        titel: String::from("Rust lernen"),
        erledigt: false,
    };

    aufgabe.anzeigen();
}

pub fn structs_2() {
    let mut aufgabe = Aufgabe::new("Structs üben");

    aufgabe.anzeigen();
    aufgabe.abschliessen();
    aufgabe.anzeigen();
}

fn main() {
    structs_1();
    structs_2();
}