// Rust-Spotlight: Lifetimes
// Lifetimes zeigen an, wie lange eine Referenz gültig ist
// Sie verhindern, dass Code auf Daten zugreift, die bereits freigegeben wurden

// 1. Basis: Lifetime in Funktionen mit Referenzen
// Diese Funktion sagt: "Ich gebe eine Referenz zurück, deren Lifetime der kürzeste ist
// von beiden Input-Referenzen"
fn longer<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// 2. Lifetime in Strukturen
// 'a sagt: "Diese Struktur hält eine Referenz, die mindestens so lange lebt wie die Struct"
#[derive(Debug)]
struct Article<'a> {
    title: &'a str,
    content: &'a str,
}

// 3. Mehrere Lifetimes in Strukturen
#[derive(Debug)]
struct Config<'a, 'b> {
    database: &'a str,
    api_key: &'b str,
}

// 4. Impl Block mit Lifetimes
impl<'a> Article<'a> {
    fn new(title: &'a str, content: &'a str) -> Article<'a> {
        Article { title, content }
    }

    fn summary(&self) -> String {
        format!("Titel: {} ({})", self.title, self.content.len())
    }

    // Diese Methode gibt eine Referenz mit der Lifetime der Struktur zurück
    fn get_title(&self) -> &'a str {
        self.title
    }
}

// 5. Lifetime Bounds: Ein generischer Typ muss 'static sein
fn print_it<'a>(input: &'a str) {
    println!("Eingabe: {}", input);
}

// 6. 'static Lifetime: Daten, die für die gesamte Programmlaufzeit existieren
fn static_lifetime() -> &'static str {
    "Ich bin ein String Literal mit 'static Lifetime"
}

// 7. Komplexeres Beispiel: Drei Lifetimes
#[derive(Debug)]
struct Parser<'input, 'output> {
    input: &'input str,
    output: &'output mut String,
}

impl<'input, 'output> Parser<'input, 'output> {
    fn new(input: &'input str, output: &'output mut String) -> Self {
        Parser { input, output }
    }

    fn parse(&mut self) {
        self.output.push_str("Parsing: ");
        self.output.push_str(self.input);
    }
}

// 8. Lifetime Elision - Der Compiler kann Lifetimes oft selbst erraten
// Diese drei Funktionen sind äquivalent:

// Explizite Lifetime
fn first_explicit<'a>(x: &'a str) -> &'a str {
    x
}

// Lifetime Elision - Compiler füllt automatisch aus
fn first_implicit(x: &str) -> &str {
    x
}

// Für &self ist die Lifetime die Lifetime von &self
#[derive(Debug)]
struct Text {
    content: String,
}

impl Text {
    fn get_content(&self) -> &str {
        &self.content
    }
}

// 9. Lifetime mit generischen Typen
fn process<'a, T: std::fmt::Display>(item: &'a T) -> &'a T {
    println!("Verarbeite: {}", item);
    item
}

fn main() {
    println!("=== LIFETIMES in Rust ===\n");

    // 1. Basis Lifetime in Funktionen
    println!("1. Lifetime in Funktionen:");
    let str1 = "Hallo";
    let str2 = "Rust";
    let result = longer(str1, str2);
    println!("   Längerer String: {}\n", result);

    // 2. Lifetime in Strukturen
    println!("2. Lifetime in Strukturen:");
    let title = "Einführung in Rust";
    let content = "Rust ist eine Systemprogrammiersprache mit Fokus auf Speichersicherheit.";
    let article = Article { title, content };
    println!("   {:?}\n", article);

    // 3. Lifetime Methoden
    println!("3. Lifetime in Impl Blöcken:");
    let title = "Borrowing verstehen";
    let content = "Rust's Borrow Checker hilft, Speicherfehler zu vermeiden.";
    let article = Article::new(title, content);
    println!("   Summary: {}", article.summary());
    println!("   Title: {}\n", article.get_title());

    // 4. Mehrere Lifetimes
    println!("4. Mehrere Lifetimes in einer Struktur:");
    let db_url = "localhost:5432";
    let api_key = "secret-key-12345";
    let config = Config {
        database: db_url,
        api_key,
    };
    println!("   DB: {}", config.database);
    println!("   API-Key: {}\n", config.api_key);

    // 5. Static Lifetime
    println!("5. 'static Lifetime:");
    let static_str = static_lifetime();
    println!("   {}\n", static_str);

    // 6. Parser Beispiel
    println!("6. Komplexes Beispiel - Parser:");
    let input = "Hello World";
    let mut output = String::new();
    {
        let mut parser = Parser::new(input, &mut output);
        parser.parse();
    }
    println!("   {}\n", output);

    // 7. Lifetime Elision
    println!("7. Lifetime Elision:");
    let text = "Lifetime Elision macht Code kürzer";
    let explicit = first_explicit(text);
    let implicit = first_implicit(text);
    println!("   Explizit: {}", explicit);
    println!("   Implizit: {}\n", implicit);

    // 8. &self Lifetime (implizit)
    println!("8. &self hat implizite Lifetime:");
    let text = Text {
        content: "Dieser Text lebt in der Struktur".to_string(),
    };
    let content_ref = text.get_content();
    println!("   Content: {}\n", content_ref);

    // 9. Lifetime-Demonstation: Was nicht funktioniert
    println!("9. Warum Lifetimes wichtig sind:");
    {
        // Das funktioniert NICHT (Compiler Error):
        // let value = "Ich bin kurz".to_string();
        // let reference = &value;
        // drop(value); // value wird hier freigegeben
        // println!("{}", reference);  // ERROR: reference ist ungültig!
        
        println!("   (Diese Situation wird vom Borrow Checker verhindert)\n");
    }

    // 10. Praktisches Lifetime Beispiel
    println!("10. Praktisches Beispiel:");
    
    struct Document<'a> {
        name: &'a str,
        content: &'a str,
    }

    impl<'a> Document<'a> {
        fn is_long(&self) -> bool {
            self.content.len() > 100
        }
    }

    let doc_name = "Rust Guide";
    let doc_content = "Dies ist eine umfangreiche Dokumentation über Rust und wie man sichere, \
                       schnelle Systeme entwickelt. Der Fokus liegt auf Speichersicherheit ohne \
                       Garbage Collector.";
    
    let doc = Document {
        name: doc_name,
        content: doc_content,
    };

    println!("   Dokument: {}", doc.name);
    println!("   Länge: {} Zeichen", doc.content.len());
    println!("   Ist lang (>100 Zeichen): {}", doc.is_long());

    println!("\n=== Lifetime Regeln ===");
    println!("1. Jede Referenz hat eine Lifetime");
    println!("2. Wenn Funktionen Referenzen zurückgeben, Lifetimes angeben");
    println!("3. Compiler nutzt Lifetime Elision für einfache Fälle");
    println!("4. 'static bedeutet: Lebt für die gesamte Programmlaufzeit");
    println!("5. Lifetimes verhindern Use-After-Free Fehler!");
}
