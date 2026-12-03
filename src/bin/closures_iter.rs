

fn main() {


    let verdoppeln = |x: i32| x * 2;

    println!("{}", verdoppeln(5)); // 10

    let addieren = |a: i32, b: i32| a + b;

    println!("{}", addieren(3, 4)); // 7


    let faktor = 3;
    let multiplizieren = |x: i32| x * faktor;

    println!("{}", multiplizieren(5)); // 15


    let zahlen = vec![1, 2, 3];
    let quadrate: Vec<i32> = zahlen.iter()
        .map(|x| x * x)
        .collect();

    println!("{quadrate:?}"); // [1, 4, 9]

let zahlen = vec![1, 2, 3, 4, 5, 6];

let gerade: Vec<i32> = zahlen.iter()
    .copied()
    .filter(|&zahl| zahl % 2 == 0)
    .collect();

println!("{gerade:?}"); // [2, 4, 6]

let aufgaben = vec![
        Aufgabe { titel: String::from("Rust lernen") },
        Aufgabe { titel: String::from("Todo-App bauen") },
    ];

    let titel: Vec<&str> = aufgaben.iter()
        .map(|aufgabe| aufgabe.titel.as_str())
        .collect();

    println!("{titel:?}"); // ["Rust lernen", "Todo-App bauen"]

}

struct Aufgabe {
    titel: String,
}
