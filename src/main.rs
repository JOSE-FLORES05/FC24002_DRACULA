use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let ruta = "Dracula.txt";
    let palabra_objetivo_original = "Dracula";
    let palabra_objetivo = palabra_objetivo_original.to_lowercase();
    let mut contador = 0;

    println!("CONTADOR DE PALABRAS - DRÁCULA");
    println!("--------------------------------------------");

    let archivo = File::open(ruta).expect("No se encontró el archivo libro.txt");
    let lector = BufReader::new(archivo);

    for linea in lector.lines() {
        if let Ok(contenido) = linea {
            let contenido_min = contenido.to_lowercase();

            for palabra in contenido_min.split_whitespace() {
                let limpia: String = palabra
                    .chars()
                    .filter(|c| c.is_alphabetic())
                    .collect();

                if limpia == palabra_objetivo {
                    contador += 1;
                }
            }
        }
    }

    println!("RESULTADO FINAL");
    println!("La palabra '{}' aparece {} veces.", palabra_objetivo_original, contador);
}
