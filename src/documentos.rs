//! O que a API recebe, as regras de cada documento e o que vai para o modelo.

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use utoipa::ToSchema;

use crate::{
    cadastro,
    cor::{self, Cores},
    dinheiro,
    erro::Campo,
    gerador::Modelo,
};

/// Quem emite, paga, contrata ou presta o serviço.
#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Pessoa {
    pub nome: String,
    /// CPF ou CNPJ, com ou sem pontuação. Aceita o CNPJ com letras.
    pub documento: Option<String>,
    pub email: Option<String>,
    pub telefone: Option<String>,
    pub endereco: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Recibo {
    pub numero: String,
    pub emitente: Pessoa,
    pub pagador: Pessoa,
    pub valor_centavos: i64,
    /// Completa a frase "referente a…".
    pub referente_a: String,
    /// Completa a frase "Pagamento feito por…", como `Pix`.
    pub forma_pagamento: Option<String>,
    pub cidade: String,
    pub data: NaiveDate,
    /// Cor da marca, no formato `#rrggbb`.
    pub cor: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Etapa {
    pub nome: String,
    pub descricao: String,
    /// Duração em dias. As etapas acontecem uma depois da outra.
    pub dias: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub descricao: String,
    pub quantidade: u32,
    pub valor_unitario_centavos: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Proposta {
    pub numero: String,
    pub emitente: Pessoa,
    pub cliente: Pessoa,
    /// Aparece grande na capa.
    pub titulo: String,
    pub resumo: String,
    pub etapas: Vec<Etapa>,
    pub itens: Vec<Item>,
    /// Como o cliente paga, em uma frase.
    pub pagamento: String,
    pub data: NaiveDate,
    pub validade: NaiveDate,
    /// Cor da marca, no formato `#rrggbb`.
    pub cor: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Parcela {
    pub descricao: String,
    pub valor_centavos: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Contrato {
    pub numero: String,
    pub contratante: Pessoa,
    pub contratado: Pessoa,
    /// Completa a frase "prestará o seguinte serviço: …".
    pub objeto: String,
    pub entregas: Vec<String>,
    /// O valor total do contrato é a soma das parcelas.
    pub parcelas: Vec<Parcela>,
    pub inicio: NaiveDate,
    pub termino: NaiveDate,
    /// Rodadas de revisão incluídas em cada entrega.
    pub revisoes: u8,
    /// Dias de aviso para encerrar antes do prazo. O padrão é 15.
    #[serde(default = "aviso_padrao")]
    pub aviso_dias: u16,
    pub foro: String,
    pub cidade: String,
    pub data: NaiveDate,
    /// Cor da marca, no formato `#rrggbb`.
    pub cor: Option<String>,
}

fn aviso_padrao() -> u16 {
    15
}

/// Um documento que a API sabe gerar.
pub trait Gerar: Send + 'static {
    const MODELO: Modelo;
    /// Confere as regras e monta os dados do modelo, ou lista tudo o que está errado.
    fn preparar(&self) -> Result<Value, Vec<Campo>>;
    fn nome_arquivo(&self) -> String;
}

/// Junta todos os problemas, para a pessoa corrigir de uma vez só.
#[derive(Default)]
struct Conferencia(Vec<Campo>);

impl Conferencia {
    fn problema(&mut self, campo: impl Into<String>, problema: impl Into<String>) {
        self.0.push(Campo { campo: campo.into(), problema: problema.into() });
    }

    fn texto(&mut self, campo: &str, valor: &str, maximo: usize) -> String {
        let limpo = valor.trim();
        if limpo.is_empty() {
            self.problema(campo, "Preencha este campo.");
        } else if limpo.chars().count() > maximo {
            self.problema(campo, format!("Use até {maximo} caracteres."));
        }
        limpo.to_owned()
    }

    /// Texto que completa uma frase do modelo, que já põe o ponto final.
    fn trecho(&mut self, campo: &str, valor: &str, maximo: usize) -> String {
        self.texto(campo, valor.trim_end().trim_end_matches('.'), maximo)
    }

    fn opcional(&mut self, campo: &str, valor: &Option<String>, maximo: usize) -> Option<String> {
        valor.as_ref().filter(|v| !v.trim().is_empty()).map(|v| self.texto(campo, v, maximo))
    }

    fn pessoa(&mut self, campo: &str, p: &Pessoa) -> Value {
        let documento = p.documento.as_ref().filter(|d| !d.trim().is_empty()).and_then(|d| {
            let formatado = cadastro::formatar(d);
            if formatado.is_none() {
                self.problema(format!("{campo}.documento"), "CPF ou CNPJ inválido.");
            }
            formatado
        });
        json!({
            "nome": self.texto(&format!("{campo}.nome"), &p.nome, 80),
            "documento": documento,
            "email": self.opcional(&format!("{campo}.email"), &p.email, 80),
            "telefone": self.opcional(&format!("{campo}.telefone"), &p.telefone, 30),
            "endereco": self.opcional(&format!("{campo}.endereco"), &p.endereco, 160),
        })
    }

    fn valor(&mut self, campo: &str, centavos: i64) {
        if !(1..=dinheiro::MAXIMO).contains(&centavos) {
            self.problema(campo, "Use um valor entre R$ 0,01 e R$ 999.999.999,99, em centavos.");
        }
    }

    fn lista(&mut self, campo: &str, tamanho: usize, maximo: usize) {
        if !(1..=maximo).contains(&tamanho) {
            self.problema(campo, format!("Envie de 1 a {maximo}."));
        }
    }

    fn cores(&mut self, cor: &Option<String>) -> Option<Cores> {
        let cores = Cores::da_marca(cor.as_deref().unwrap_or(cor::PADRAO));
        if cores.is_none() {
            self.problema("cor", "Use o formato #rrggbb, como #a80f3c.");
        }
        cores
    }

    fn concluir(self, dados: Value) -> Result<Value, Vec<Campo>> {
        if self.0.is_empty() { Ok(dados) } else { Err(self.0) }
    }
}

fn data_longa(d: NaiveDate) -> String {
    const MESES: [&str; 12] = [
        "janeiro",
        "fevereiro",
        "março",
        "abril",
        "maio",
        "junho",
        "julho",
        "agosto",
        "setembro",
        "outubro",
        "novembro",
        "dezembro",
    ];
    let dia = if d.day() == 1 { "1º".into() } else { d.day().to_string() };
    format!("{dia} de {} de {}", MESES[d.month0() as usize], d.year())
}

/// Nome seguro para o cabeçalho `Content-Disposition`.
fn arquivo(tipo: &str, numero: &str) -> String {
    let numero: String =
        numero.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    format!("{tipo}-{}.pdf", numero.trim_matches('-'))
}

impl Gerar for Recibo {
    const MODELO: Modelo = Modelo::Recibo;

    fn preparar(&self) -> Result<Value, Vec<Campo>> {
        let mut c = Conferencia::default();
        c.valor("valor_centavos", self.valor_centavos);
        let dados = json!({
            "cores": c.cores(&self.cor),
            "numero": c.texto("numero", &self.numero, 20),
            "emitente": c.pessoa("emitente", &self.emitente),
            "pagador": c.pessoa("pagador", &self.pagador),
            "valor": dinheiro::formatar(self.valor_centavos.max(0)),
            "valor_extenso": dinheiro::por_extenso(self.valor_centavos.clamp(0, dinheiro::MAXIMO)),
            "referente_a": c.trecho("referente_a", &self.referente_a, 240),
            "forma_pagamento": c.opcional("forma_pagamento", &self.forma_pagamento, 40),
            "cidade": c.texto("cidade", &self.cidade, 60),
            "data": data_longa(self.data),
            "data_curta": self.data.format("%d/%m/%Y").to_string(),
        });
        c.concluir(dados)
    }

    fn nome_arquivo(&self) -> String {
        arquivo("recibo", &self.numero)
    }
}

impl Gerar for Proposta {
    const MODELO: Modelo = Modelo::Proposta;

    fn preparar(&self) -> Result<Value, Vec<Campo>> {
        let mut c = Conferencia::default();
        c.lista("etapas", self.etapas.len(), 20);
        c.lista("itens", self.itens.len(), 50);
        if self.validade < self.data {
            c.problema("validade", "A validade não pode ser antes da data da proposta.");
        }

        let mut dia = 0;
        let mut etapas = Vec::new();
        for (i, e) in self.etapas.iter().enumerate().take(20) {
            if !(1..=730).contains(&e.dias) {
                c.problema(format!("etapas[{i}].dias"), "Use de 1 a 730 dias.");
            }
            let dias = e.dias.clamp(1, 730);
            let periodo = if dias == 1 {
                format!("Dia {}", dia + 1)
            } else {
                format!("{dias} dias, do {}º ao {}º", dia + 1, dia + dias)
            };
            etapas.push(json!({
                "nome": c.texto(&format!("etapas[{i}].nome"), &e.nome, 80),
                "descricao": c.texto(&format!("etapas[{i}].descricao"), &e.descricao, 400),
                "inicio": dia, "dias": dias, "periodo": periodo,
            }));
            dia += dias;
        }

        let mut total = 0i64;
        let mut itens = Vec::new();
        for (i, item) in self.itens.iter().enumerate().take(50) {
            c.valor(&format!("itens[{i}].valor_unitario_centavos"), item.valor_unitario_centavos);
            if !(1..=100_000).contains(&item.quantidade) {
                c.problema(format!("itens[{i}].quantidade"), "Use de 1 a 100.000.");
            }
            let subtotal =
                item.valor_unitario_centavos.max(0).saturating_mul(item.quantidade.into());
            total = total.saturating_add(subtotal);
            itens.push(json!({
                "descricao": c.texto(&format!("itens[{i}].descricao"), &item.descricao, 160),
                "quantidade": item.quantidade.to_string(),
                "unitario": dinheiro::formatar(item.valor_unitario_centavos.max(0)),
                "total": dinheiro::formatar(subtotal),
            }));
        }
        if total > dinheiro::MAXIMO {
            c.problema("itens", "O total passa de R$ 999.999.999,99.");
        }

        let dados = json!({
            "cores": c.cores(&self.cor),
            "numero": c.texto("numero", &self.numero, 20),
            "emitente": c.pessoa("emitente", &self.emitente),
            "cliente": c.pessoa("cliente", &self.cliente),
            "titulo": c.trecho("titulo", &self.titulo, 120),
            "resumo": c.texto("resumo", &self.resumo, 2000),
            "etapas": etapas,
            "total_dias": dia.max(1),
            "itens": itens,
            "total": dinheiro::formatar(total),
            "pagamento": c.texto("pagamento", &self.pagamento, 200),
            "data": data_longa(self.data),
            "validade": data_longa(self.validade),
        });
        c.concluir(dados)
    }

    fn nome_arquivo(&self) -> String {
        arquivo("proposta", &self.numero)
    }
}

impl Gerar for Contrato {
    const MODELO: Modelo = Modelo::Contrato;

    fn preparar(&self) -> Result<Value, Vec<Campo>> {
        let mut c = Conferencia::default();
        c.lista("entregas", self.entregas.len(), 40);
        c.lista("parcelas", self.parcelas.len(), 36);
        if self.termino < self.inicio {
            c.problema("termino", "O término não pode ser antes do início.");
        }
        if !(1..=180).contains(&self.aviso_dias) {
            c.problema("aviso_dias", "Use de 1 a 180 dias.");
        }
        // Um contrato precisa dizer exatamente quem são as partes.
        for (campo, p) in [("contratante", &self.contratante), ("contratado", &self.contratado)] {
            if p.documento.as_deref().is_none_or(|d| d.trim().is_empty()) {
                c.problema(format!("{campo}.documento"), "Informe o CPF ou CNPJ.");
            }
        }

        let entregas: Vec<_> = (self.entregas.iter().enumerate().take(40))
            .map(|(i, e)| c.texto(&format!("entregas[{i}]"), e, 300))
            .collect();
        let mut total = 0i64;
        let mut parcelas = Vec::new();
        for (i, p) in self.parcelas.iter().enumerate().take(36) {
            c.valor(&format!("parcelas[{i}].valor_centavos"), p.valor_centavos);
            total = total.saturating_add(p.valor_centavos.max(0));
            parcelas.push(json!({
                "descricao": c.texto(&format!("parcelas[{i}].descricao"), &p.descricao, 160),
                "valor": dinheiro::formatar(p.valor_centavos.max(0)),
            }));
        }
        if total > dinheiro::MAXIMO {
            c.problema("parcelas", "O total passa de R$ 999.999.999,99.");
        }

        let dados = json!({
            "cores": c.cores(&self.cor),
            "numero": c.texto("numero", &self.numero, 20),
            "contratante": c.pessoa("contratante", &self.contratante),
            "contratado": c.pessoa("contratado", &self.contratado),
            "objeto": c.trecho("objeto", &self.objeto, 1000),
            "entregas": entregas,
            "parcelas": parcelas,
            "total": dinheiro::formatar(total),
            "total_extenso": dinheiro::por_extenso(total.min(dinheiro::MAXIMO)),
            "inicio": data_longa(self.inicio),
            "termino": data_longa(self.termino),
            "revisoes": self.revisoes,
            "aviso_dias": self.aviso_dias,
            "foro": c.trecho("foro", &self.foro, 80),
            "cidade": c.texto("cidade", &self.cidade, 60),
            "data": data_longa(self.data),
        });
        c.concluir(dados)
    }

    fn nome_arquivo(&self) -> String {
        arquivo("contrato", &self.numero)
    }
}
