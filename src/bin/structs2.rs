// Dieses Beispiel definiert einen öffentlichen Kontakttyp mit privaten Feldern.
// Die Funktion new übernimmt Name und E-Mail-Adresse, und die Zugriffsmethoden leihen sie als &str aus.

pub struct Contact {
    name: String,
    email: String,
}



// funktionen für Contact hinzufügen
impl Contact {
    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_email(&self) -> &str {
        &self.email
    }
}

impl Contact {
    pub fn new(name: String, email: String) -> Contact {
        Contact { name, email }
    }
}

fn main() {
    let contact = Contact::new(
        String::from("Micha"),
        String::from("micha@example.com"),
    );

    println!("Name: {}", contact.get_name());
    println!("E-Mail: {}", contact.get_email());
}