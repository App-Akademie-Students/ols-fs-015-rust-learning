// Dieses Beispiel wandelt Texte mit parse in Ganzzahlen um.
// Es zeigt, wie man einen ParseIntError mit match behandelt oder ihn mit ? an den Aufrufer weitergibt.

use std::num::ParseIntError;

pub fn result_1() {
    let eingabe = "abc";

    match eingabe.parse::<i32>() {
        Ok(zahl) => println!("Gelesene Zahl: {zahl}"),
        Err(fehler) => println!("Ungültige Eingabe: {fehler}"),
    }
}

fn verdoppeln(eingabe: &str) -> Result<i32, ParseIntError> {
    let zahl = eingabe.parse::<i32>()?;
    Ok(zahl * 2)
}

pub fn result_2() {
    println!("{:?}", verdoppeln("21"));
    println!("{:?}", verdoppeln("abc"));
}

fn main() {
    result_1();
    result_2();

    let a=1;
    print!("{a}");
    let res = verdoppeln("22");
    print!("{:?}", res)
}