struct Aufgabe {
    titel: String,
    erledigt: bool,
}

fn main() {
    //kein impl notwendig, wir initialisieren das Struct direkt
    let aufgabe = Aufgabe {
        titel: String::from("Rust lernen"),
        erledigt: false,
    };

    println!("{} | erledigt: {}", aufgabe.titel, aufgabe.erledigt);
}