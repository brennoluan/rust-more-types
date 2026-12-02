fn main() {
    /*let nota1: f32 = 10f32;
    let nota2: f32 = 8f32;
    let nota3: f32 = 9.5;
    let nota4: f32 = 6.0;

    println!(
        "Nota 1 = {}, Nota 2 = {}, Nota 3 = {}, Nota 4 = {}",
        nota1, nota2, nota3, nota4
    );*/

    //let notas: [f32; 4] = [10.0, 8.0, 9.5, 6.0];
    let notas: [f32; 4] = [6.5; 4];
    let inteiro: usize = 0;

    println!("{}", notas[inteiro]);
    /*println!(
        "Nota 1 = {}, Nota 2 = {}, Nota 3 = {}, Nota 4 = {}",
        notas[0], notas[1], notas[2], notas[3]
    );*/

    for idx in 0..notas.len() {
        println!("Nota {} = {}", idx + 1, notas[idx]);
    }

    matriz();

    println!("É fim de semana? {}", eh_fim_de_semana(DiaDaSemana::Quarta));

    cores();

    conteudo_opcional();

    vectors();

    conta_corrente();
}

fn matriz() {
    let matriz: [[f32; 3]; 2] = [[0.0, 1.2, 0.1], [1.3, 0.3, 1.4]];

    for linha in matriz {
        for item in linha {
            println!("Item = {}", item);
        }
    }
}

#[allow(dead_code)]
enum DiaDaSemana {
    Domingo,
    Segunda,
    Terca,
    Quarta,
    Quinta,
    Sexta,
    Sabado,
}

fn eh_fim_de_semana(dia_da_semana: DiaDaSemana) -> bool {
    match dia_da_semana {
        DiaDaSemana::Domingo | DiaDaSemana::Sabado => true,
        _ => false,
    }
}

#[allow(dead_code)]
enum Color {
    Red,
    Green,
    Blue,
    RgbColor(u8, u8, u8),
    CymkColor { c: u8, y: u8, m: u8, k: u8 },
}

fn cores() {
    let cor = Color::RgbColor(12, 5, 32);

    println!(
        "Cor = {}",
        match cor {
            Color::Red => "Vermelho",
            Color::Green => "Verde",
            Color::Blue => "Azul",
            Color::RgbColor(0, 0, 0)
            | Color::CymkColor {
                c: _,
                y: _,
                m: _,
                k: 255,
            } => "Preto",
            Color::RgbColor(_, green, _) => {
                println!("Valor do verde = {}", green);
                "RGB Desconhecida"
            }
            Color::CymkColor {
                c: _,
                y: _,
                m: _,
                k: _,
            } => "CYMK Desconhecida",
        }
    )
}

fn conteudo_opcional() {
    let conteudo_arquivo = ler_arquivo(String::from(""));

    match &conteudo_arquivo {
        Some(conteudo) => print!("{}", conteudo),
        None => println!("Arquivo não existe"),
    };

    println!("{:?}", conteudo_arquivo);

    if let Some(conteudo) = conteudo_arquivo {
        println!("Conteúdo do arquivo = {}", conteudo);
    }
}

fn ler_arquivo(_caminho_arquivo: String) -> Option<String> {
    Some(String::from("Conteúdo do arquivo"))
    //None
}

fn vectors() {
    let mut notas: Vec<f32> = Vec::with_capacity(4);
    notas.push(10.0);
    notas.push(8.0);
    notas.push(6.5);

    println!("Capacidade = {}", notas.capacity());

    println!("Notas = {:?}", notas);

    notas.push(6.8);
    println!("Capacidade = {}", notas.capacity());
    println!("Notas = {:?}", notas);

    println!("Nota 1 = {}", notas[0]);

    println!(
        "Nota 6 = {:?}",
        match notas.get(7) {
            Some(nota) => *nota,
            None => 0.0,
        }
    );
    /*
    if let Some(nota) = notas.pop() {
        println!("Nota removida = {}", nota);
        println!("{:?}", notas);
    }

    while let Some(nota) = notas.pop() {
        println!("Nota removida = {}", nota);
    }*/

    for nota in &notas {
        println!("Nota = {}", nota);
    }

    println!("{:?}", notas);
}

struct Conta {
    titular: Titular,
    saldo: f64,
}

impl Conta {
    fn sacar(&mut self, valor: f64) {
        self.saldo -= valor;
    }
}

struct Titular {
    nome: String,
    sobrenome: String,
}

fn conta_corrente() {
    let mut conta: Conta = Conta {
        titular: Titular {
            nome: String::from("Brenno"),
            sobrenome: String::from("Luan"),
        },
        saldo: 100.0,
    };

    // let titular_conta: String = String::from("Brenno");
    // let saldo_conta: f64 = 100.0;
    conta.sacar(50.0);

    println!(
        "Titular da conta = {} {}, Saldo da conta = {}",
        conta.titular.nome, conta.titular.sobrenome, conta.saldo
    );
}
