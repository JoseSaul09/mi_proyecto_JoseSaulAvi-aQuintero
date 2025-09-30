// Para el Debug se necesita habilitar la macro derive
#[derive(Debug)]
struct Persona {
    nombre: String,
    edad: u8,
}

fn main() {
    // ===== Declaración de variables =====
    let entero: i32 = 10;              
    let mut contador: i32 = 0;     
    let nombre: &str = "Saúl";         
    let decimal: f64 = 3.14;           
    let booleano: bool = true;         

    println!("Entero: {}", entero);
    println!("Contador inicial: {}", contador);   
    println!("Nombre: {}", nombre);
    println!("Decimal: {}", decimal);
    println!("Booleano: {}", booleano);
    contador += 5;
    println!("Contador después de sumarle 5: {}", contador); 

    // ===== Operaciones básicas =====
    let suma = 5 + 3;
    let resta = 10 - 4;
    let multiplicacion = 6 * 7;
    let division = 20 / 4;
    let modulo = 20 % 3;
    let resultado = entero * contador;

    println!("\n=== Operaciones Básicas ===");
    println!("5 + 3 = {}", suma);
    println!("10 - 4 = {}", resta);
    println!("6 * 7 = {}", multiplicacion);
    println!("20 / 4 = {}", division);
    println!("20 % 3 = {}", modulo);
    println!("Entero ({}) * Contador ({}) = {}", entero, contador, resultado);

    // ===== Tupla =====
    let tupla: (i32, f64, &str) = (42, 6.28, "Hola");
    println!("\n=== Tupla ===");
    println!("Tupla completa: {:?}", tupla);      
    println!("Primer elemento: {}", tupla.0);     
    println!("Segundo elemento: {}", tupla.1);
    println!("Tercer elemento: {}", tupla.2);

    // ===== Array =====
    let arreglo: [i32; 4] = [10, 20, 30, 40];
    println!("\n=== Arreglo ===");
    println!("Arreglo completo: {:?}", arreglo);
    println!("Primer elemento: {}", arreglo[0]);
    println!("Recorriendo con for:");
    for (i, val) in arreglo.iter().enumerate() {
        println!("Índice {} => {}", i, val);
    }

    // ===== Debug con struct =====
    let persona = Persona {
        nombre: String::from("Saúl"),
        edad: 22,
    };
    println!("\n=== Implementando Debug ===");
    println!("Persona con Debug: {:?}", persona);
}
