//! Validação e formatação de CPF e CNPJ, incluindo o CNPJ com letras (julho de 2026).

fn digito(valores: &[u32], pesos: impl Iterator<Item = u32>) -> u32 {
    let soma: u32 = valores.iter().zip(pesos).map(|(v, p)| v * p).sum();
    match soma % 11 {
        0 | 1 => 0,
        resto => 11 - resto,
    }
}

/// Devolve o documento formatado, como `CPF 123.456.789-09`, ou `None` se for inválido.
pub fn formatar(texto: &str) -> Option<String> {
    let limpo: String = texto
        .chars()
        .filter(|c| !matches!(c, '.' | '-' | '/' | ' '))
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if !limpo.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_uppercase()) {
        return None;
    }
    // Vale para os dois: cada caractere é o código ASCII menos 48.
    let v: Vec<u32> = limpo.bytes().map(|b| u32::from(b) - 48).collect();
    let repetido = v.iter().all(|x| Some(x) == v.first());
    match v.len() {
        11 if !repetido && limpo.bytes().all(|b| b.is_ascii_digit()) => {
            let certo = digito(&v[..9], (2..=10).rev()) == v[9]
                && digito(&v[..10], (2..=11).rev()) == v[10];
            let (a, b, c, d) = (&limpo[..3], &limpo[3..6], &limpo[6..9], &limpo[9..]);
            certo.then(|| format!("CPF {a}.{b}.{c}-{d}"))
        }
        14 if !repetido => {
            let pesos = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
            let certo = digito(&v[..12], pesos[1..].iter().copied()) == v[12]
                && digito(&v[..13], pesos.iter().copied()) == v[13];
            let (a, b, c) = (&limpo[..2], &limpo[2..5], &limpo[5..8]);
            certo.then(|| format!("CNPJ {a}.{b}.{c}/{}-{}", &limpo[8..12], &limpo[12..]))
        }
        _ => None,
    }
}

#[cfg(test)]
mod testes {
    use super::formatar;

    #[test]
    fn aceita_cpf_e_os_dois_tipos_de_cnpj() {
        assert_eq!(formatar("12345678909").as_deref(), Some("CPF 123.456.789-09"));
        assert_eq!(formatar("11.222.333/0001-81").as_deref(), Some("CNPJ 11.222.333/0001-81"));
        // Exemplo oficial do CNPJ com letras.
        assert_eq!(formatar("12.abc.345/01de-35").as_deref(), Some("CNPJ 12.ABC.345/01DE-35"));
    }

    #[test]
    fn recusa_documento_errado() {
        for ruim in [
            "",
            "123",
            "12345678900",
            "11111111111",
            "11222333000180",
            "12ABC34501DE3A",
            "ção45678909",
        ] {
            assert_eq!(formatar(ruim), None, "{ruim}");
        }
    }
}
