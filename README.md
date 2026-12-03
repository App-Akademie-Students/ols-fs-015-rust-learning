# Rust Spotlight

Rust Spotlight ist eine Sammlung kleiner Rust-Beispiele zum Lernen und
Nachschlagen. Die Beispiele konzentrieren sich jeweils auf ein Sprachkonzept und
zeigen unter anderem, wie Rust mit Typen, Besitz und Referenzen umgeht. Das
Projekt eignet sich zum Ausprobieren von Rust-Grundlagen.

## Themen

Die Beispiele behandeln unter anderem:

- Konsolenausgabe und Formatierung
- Ownership, Borrowing, Slices und Lifetimes
- Structs, Enums und Pattern Matching
- Funktionen, Generics und Traits
- Closures und Iteratoren
- Makros
- Fehlerbehandlung mit `Option` und `Result`
- Datenstrukturen wie Arrays, Tupel und Vektoren

Die Beispiele liegen in `src/bin/`; die Dateinamen bestimmen die Namen der
Cargo-Binärziele. Die Datei `src/main.rs` enthält den einfachen Einstiegspunkt
des Pakets. Einige Beispiele sind noch unvollständig und lassen sich daher
möglicherweise nicht kompilieren.

## Voraussetzungen

- Rust und Cargo (Rust Edition 2024)

Das Projekt verwendet derzeit keine zusätzlichen Cargo-Abhängigkeiten.

## Beispiele ausführen

Im Projektverzeichnis kannst du den Einstiegspunkt starten:

```sh
cargo run
```

Ein einzelnes Beispiel startest du mit seinem Dateinamen ohne `.rs`. Zum Beispiel:

```sh
cargo run --bin closures_b
cargo run --bin iterators
```

## Lernhinweis

Die Beispiele sind bewusst klein und direkt gehalten. Ändere Werte oder
Ausdrücke und führe das jeweilige Programm erneut aus. Compilerdiagnosen können
helfen, typische Regeln zu Ownership, Borrowing und Lifetimes besser zu
verstehen.
