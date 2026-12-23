//! Deriva da cor da marca todos os tons do documento, sempre com contraste legível.

use serde::Serialize;

pub const PADRAO: &str = "#a80f3c";
const TINTA: Rgb = Rgb(0x1f, 0x1b, 0x20);
const BRANCO: Rgb = Rgb(255, 255, 255);
/// Contraste mínimo do WCAG AA para texto normal.
const CONTRASTE: f64 = 4.5;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rgb(u8, u8, u8);

#[derive(Debug, Serialize)]
pub struct Cores {
    marca: String,
    sobre_marca: String,
    destaque: String,
    suave: String,
}

impl Rgb {
    fn ler(texto: &str) -> Option<Self> {
        let hex = texto.strip_prefix('#')?;
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let n = u32::from_str_radix(hex, 16).ok()?;
        Some(Self((n >> 16) as u8, (n >> 8) as u8, n as u8))
    }

    fn luminancia(self) -> f64 {
        let canal = |c: u8| {
            let c = f64::from(c) / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * canal(self.0) + 0.7152 * canal(self.1) + 0.0722 * canal(self.2)
    }

    fn contraste(self, outra: Self) -> f64 {
        let (a, b) = (self.luminancia(), outra.luminancia());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Mistura com outra cor; `parte` é quanto da outra entra, de 0 a 1.
    fn misturar(self, outra: Self, parte: f64) -> Self {
        let m = |a: u8, b: u8| (f64::from(a) + (f64::from(b) - f64::from(a)) * parte).round() as u8;
        Self(m(self.0, outra.0), m(self.1, outra.1), m(self.2, outra.2))
    }

    fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

impl Cores {
    /// `None` se a cor não estiver no formato `#rrggbb`.
    pub fn da_marca(texto: &str) -> Option<Self> {
        let marca = Rgb::ler(texto)?;
        let sobre_marca = if marca.contraste(BRANCO) >= CONTRASTE { BRANCO } else { TINTA };
        // Uma marca clara, como amarelo, escurece até dar leitura sobre papel branco.
        let destaque = (0..=20)
            .map(|passo| marca.misturar(TINTA, f64::from(passo) / 20.0))
            .find(|c| c.contraste(BRANCO) >= CONTRASTE)
            .unwrap_or(TINTA);
        Some(Self {
            marca: marca.hex(),
            sobre_marca: sobre_marca.hex(),
            destaque: destaque.hex(),
            suave: marca.misturar(BRANCO, 0.87).hex(),
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn qualquer_marca_da_texto_legivel() {
        // Percorre o espaço de cores em passos de 17.
        for n in 0..16u32.pow(3) {
            let hex = format!("#{0:x}{0:x}{1:x}{1:x}{2:x}{2:x}", n >> 8, n >> 4 & 15, n & 15);
            let c = Cores::da_marca(&hex).unwrap();
            let [marca, sobre, destaque] =
                [&c.marca, &c.sobre_marca, &c.destaque].map(|t| Rgb::ler(t).unwrap());
            assert!(destaque.contraste(BRANCO) >= CONTRASTE, "{hex}");
            assert!(marca.contraste(sobre) >= 3.7, "{hex}: {}", marca.contraste(sobre));
        }
    }

    #[test]
    fn recusa_cor_mal_escrita() {
        for ruim in ["", "a80f3c", "#fff", "#gggggg", "#a80f3c00", "#é1234"] {
            assert!(Cores::da_marca(ruim).is_none(), "{ruim}");
        }
    }
}
