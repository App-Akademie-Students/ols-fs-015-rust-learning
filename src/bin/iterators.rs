// Rust-Spotlight: Iteratoren
// Iteratoren verarbeiten Werte der Reihe nach. Adapter sind lazy und werden
// erst ausgefuehrt, wenn ein Consumer wie collect oder sum die Werte anfordert.

// Ein eigener Iterator: Counter liefert Werte von 1 bis einschließlich max.
struct Counter {
    current: u32,
    max: u32,
}

impl Counter {
    fn new(max: u32) -> Self {
        Self { current: 0, max }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current < self.max {
            self.current += 1;
            Some(self.current)
        } else {
            None
        }
    }
}

fn main() {
    println!("=== ITERATOREN in Rust ===\n");

    // 1. Iteratoren direkt verwenden
    println!("1. next() und Iterator::Item:");
    let mut numbers = [10, 20, 30].iter();
    println!("   Item-Typ: &i32");
    println!("   next(): {:?}", numbers.next());
    println!("   next(): {:?}", numbers.next());
    println!("   next(): {:?}", numbers.next());
    println!("   next(): {:?}\n", numbers.next());

    // 2. iter, iter_mut und into_iter unterscheiden sich in Ownership
    println!("2. Iterationsarten:");
    let values = vec![1, 2, 3];
    let borrowed: Vec<i32> = values.iter().map(|value: &i32| *value).collect();
    println!("   iter() leiht Werte: {:?}", borrowed);
    println!("   Original bleibt verfügbar: {:?}", values);

    let mut editable = vec![1, 2, 3];
    for value in editable.iter_mut() {
        *value *= 10;
    }
    println!("   iter_mut() erlaubt Änderungen: {:?}\n", editable);

    let owned_values = vec![String::from("Rust"), String::from("Iterator")];
    let lengths: Vec<usize> = owned_values.into_iter().map(|word| word.len()).collect();
    println!("   into_iter() verbraucht die Werte: {:?}", lengths);
    println!("   Der ursprüngliche Vector ist danach nicht mehr verfügbar.\n");

    // 3. Adapter sind lazy: Ohne Consumer passiert noch keine Iteration.
    println!("3. Lazy Evaluation:");
    let mapped = [1, 2, 3].iter().map(|number| {
        println!("   map wird für {} ausgeführt", number);
        number * 2
    });
    println!("   Adapter erstellt; map wurde noch nicht ausgeführt.");
    let doubled: Vec<i32> = mapped.collect();
    println!("   collect() fordert die Werte an: {:?}\n", doubled);

    // 4. map und filter verketten
    println!("4. Adapter: filter und map:");
    let squares_of_evens: Vec<i32> = (1..=10)
        .filter(|number| number % 2 == 0)
        .map(|number| number * number)
        .collect();
    println!("   Quadrate gerader Zahlen: {:?}\n", squares_of_evens);

    // 5. filter_map kombiniert Filtern und Umwandeln
    println!("5. Adapter: filter_map:");
    let inputs = ["12", "Rust", "34", "5x"];
    let parsed: Vec<i32> = inputs.iter().filter_map(|text| text.parse().ok()).collect();
    println!("   Gültige Zahlen aus {:?}: {:?}\n", inputs, parsed);

    // 6. enumerate und zip
    println!("6. Adapter: enumerate und zip:");
    let names = ["Ada", "Grace", "Linus"];
    for (index, name) in names.iter().enumerate() {
        println!("   {}: {}", index, name);
    }

    let scores = [95, 88, 91];
    let report: Vec<String> = names
        .iter()
        .zip(scores.iter())
        .map(|(name, score)| format!("{}: {}", name, score))
        .collect();
    println!("   zip(): {:?}\n", report);

    // 7. take, skip und chain
    println!("7. Adapter: take, skip und chain:");
    let first_three: Vec<i32> = (1..=10).take(3).collect();
    let after_three: Vec<i32> = (1..=5).skip(3).collect();
    let joined: Vec<i32> = [1, 2].iter().chain([3, 4].iter()).copied().collect();
    println!("   take(3): {:?}", first_three);
    println!("   skip(3): {:?}", after_three);
    println!("   chain(): {:?}\n", joined);

    // 8. Consumer: collect
    println!("8. Consumer: collect mit Typinferenz:");
    let words: Vec<String> = ["Rust", "ist", "schnell"]
        .iter()
        .map(|word| word.to_uppercase())
        .collect();
    println!("   Gesammelte Wörter: {:?}\n", words);

    // 9. Consumer: sum und product
    println!("9. Consumer: sum und product:");
    let sum: i32 = (1..=5).sum();
    let product: i32 = (1..=5).product();
    println!("   Summe von 1 bis 5: {}", sum);
    println!("   Produkt von 1 bis 5: {}\n", product);

    // 10. Consumer: fold
    println!("10. Consumer: fold:");
    let sentence = ["Rust", "macht", "Spaß"]
        .iter()
        .fold(String::new(), |mut output, word| {
            if !output.is_empty() {
                output.push(' ');
            }
            output.push_str(word);
            output
        });
    println!("   Zusammengesetzt: {}\n", sentence);

    // 11. Consumer: any, all, find und find_map
    println!("11. Consumer: any, all, find und find_map:");
    let values = [2, 4, 6, 7, 8];
    println!("   Enthält ungerade Zahl: {}", values.iter().any(|n| n % 2 != 0));
    println!("   Sind alle kleiner als 10: {}", values.iter().all(|n| *n < 10));
    println!("   Erste Zahl größer als 5: {:?}", values.iter().find(|n| **n > 5));

    let first_number = ["kein Wert", "42", "noch ein Wert"]
        .iter()
        .find_map(|text| text.parse::<i32>().ok());
    println!("   Erste parsebare Zahl: {:?}\n", first_number);

    // 12. Iteratoren können in for-Schleifen verwendet werden
    println!("12. for-Schleife über einen Iterator:");
    for number in Counter::new(4) {
        print!("   {} ", number);
    }
    println!("\n");

    // 13. Iteratoren sind meist erschöpfend, können aber neu erstellt werden
    println!("13. Iterator erneut erstellen:");
    let first_run: Vec<u32> = Counter::new(3).collect();
    let second_run: u32 = Counter::new(3).sum();
    println!("   collect(): {:?}", first_run);
    println!("   sum(): {}\n", second_run);

    println!("=== Wichtige Punkte ===");
    println!("1. Iteratoren liefern ihre Werte nacheinander über next().");
    println!("2. Adapter wie map und filter sind lazy.");
    println!("3. Consumer wie collect, sum und fold starten die Verarbeitung.");
    println!("4. iter() leiht, iter_mut() leiht veränderbar, into_iter() übernimmt.");
}
