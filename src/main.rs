fn main() {
    /*let nota1: f32 = 10f32;
    let nota2: f32 = 8f32;
    let nota3: f32 = 9.5;
    let nota4: f32 = 6.0;

    println!(
        "Nota 1 = {}, Nota 2 = {}, Nota 3 = {}, Nota 4 = {}",
        nota1, nota2, nota3, nota4
    );*/

    let notas: [f32; 4] = [10.0, 8.0, 9.5, 6.0];
    println!(
        "Nota 1 = {}, Nota 2 = {}, Nota 3 = {}, Nota 4 = {}",
        notas[0], notas[1], notas[2], notas[3]
    );
}
