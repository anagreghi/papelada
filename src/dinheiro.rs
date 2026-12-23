//! Valores em centavos, escritos como se escreve no Brasil.

/// Maior valor aceito: R$ 999.999.999,99.
pub const MAXIMO: i64 = 99_999_999_999;

/// `480000` vira `R$ 4.800,00`.
pub fn formatar(centavos: i64) -> String {
    let reais = (centavos / 100).to_string();
    let mut inteiro = String::new();
    for (i, digito) in reais.chars().enumerate() {
        if i > 0 && (reais.len() - i).is_multiple_of(3) {
            inteiro.push('.');
        }
        inteiro.push(digito);
    }
    // Espaço que não quebra linha entre o cifrão e o número.
    format!("R$\u{a0}{inteiro},{:02}", centavos % 100)
}

const ATE_DEZENOVE: [&str; 20] = [
    "zero",
    "um",
    "dois",
    "três",
    "quatro",
    "cinco",
    "seis",
    "sete",
    "oito",
    "nove",
    "dez",
    "onze",
    "doze",
    "treze",
    "catorze",
    "quinze",
    "dezesseis",
    "dezessete",
    "dezoito",
    "dezenove",
];
const DEZENAS: [&str; 10] = [
    "",
    "",
    "vinte",
    "trinta",
    "quarenta",
    "cinquenta",
    "sessenta",
    "setenta",
    "oitenta",
    "noventa",
];
const CENTENAS: [&str; 10] = [
    "",
    "cento",
    "duzentos",
    "trezentos",
    "quatrocentos",
    "quinhentos",
    "seiscentos",
    "setecentos",
    "oitocentos",
    "novecentos",
];

fn ate_mil(n: usize) -> String {
    match n {
        0..=19 => ATE_DEZENOVE[n].into(),
        20..=99 if n.is_multiple_of(10) => DEZENAS[n / 10].into(),
        20..=99 => format!("{} e {}", DEZENAS[n / 10], ATE_DEZENOVE[n % 10]),
        100 => "cem".into(),
        _ if n.is_multiple_of(100) => CENTENAS[n / 100].into(),
        _ => format!("{} e {}", CENTENAS[n / 100], ate_mil(n % 100)),
    }
}

fn inteiro_por_extenso(n: usize) -> String {
    let (milhoes, milhares, unidades) = (n / 1_000_000, n / 1000 % 1000, n % 1000);
    let mut grupos = Vec::new();
    if milhoes > 0 {
        let nome = if milhoes == 1 { "milhão" } else { "milhões" };
        grupos.push((milhoes, format!("{} {nome}", ate_mil(milhoes))));
    }
    if milhares > 0 {
        let texto = if milhares == 1 { "mil".into() } else { format!("{} mil", ate_mil(milhares)) };
        grupos.push((milhares, texto));
    }
    if unidades > 0 {
        grupos.push((unidades, ate_mil(unidades)));
    }
    let ultimo = grupos.len().saturating_sub(1);
    let mut texto = String::new();
    for (i, (numero, nome)) in grupos.iter().enumerate() {
        if i > 0 {
            // "mil e cem", "mil e vinte", mas "mil duzentos e trinta".
            let leva_e = i == ultimo && (*numero < 100 || numero.is_multiple_of(100));
            texto.push_str(if leva_e { " e " } else { " " });
        }
        texto.push_str(nome);
    }
    texto
}

/// `480050` vira `quatro mil e oitocentos reais e cinquenta centavos`.
pub fn por_extenso(centavos: i64) -> String {
    let (reais, resto) = ((centavos / 100) as usize, (centavos % 100) as usize);
    let parte_reais = match reais {
        0 => None,
        1 => Some("um real".to_owned()),
        // "um milhão de reais", mas "um milhão e cem reais".
        n if n.is_multiple_of(1_000_000) => Some(format!("{} de reais", inteiro_por_extenso(n))),
        n => Some(format!("{} reais", inteiro_por_extenso(n))),
    };
    let parte_centavos = match resto {
        0 => None,
        1 => Some("um centavo".to_owned()),
        n => Some(format!("{} centavos", ate_mil(n))),
    };
    match (parte_reais, parte_centavos) {
        (Some(r), Some(c)) => format!("{r} e {c}"),
        (Some(um), None) | (None, Some(um)) => um,
        (None, None) => "zero real".into(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn formata_com_pontos_e_virgula() {
        assert_eq!(formatar(5), "R$\u{a0}0,05");
        assert_eq!(formatar(480_000), "R$\u{a0}4.800,00");
        assert_eq!(formatar(MAXIMO), "R$\u{a0}999.999.999,99");
    }

    #[test]
    fn escreve_por_extenso() {
        for (centavos, esperado) in [
            (1, "um centavo"),
            (100, "um real"),
            (10_000, "cem reais"),
            (10_101, "cento e um reais e um centavo"),
            (100_000, "mil reais"),
            (110_000, "mil e cem reais"),
            (123_456, "mil duzentos e trinta e quatro reais e cinquenta e seis centavos"),
            (480_050, "quatro mil e oitocentos reais e cinquenta centavos"),
            (2_100_000, "vinte e um mil reais"),
            (100_000_000, "um milhão de reais"),
            (100_010_000, "um milhão e cem reais"),
            (250_000_000, "dois milhões e quinhentos mil reais"),
            (
                123_456_700,
                "um milhão duzentos e trinta e quatro mil quinhentos e sessenta e sete reais",
            ),
        ] {
            assert_eq!(por_extenso(centavos), esperado, "{centavos}");
        }
    }
}
