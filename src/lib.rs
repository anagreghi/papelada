//! Papelada: recibos, propostas e contratos em PDF a partir de um pedido em JSON.

mod cadastro;
mod cor;
mod dinheiro;
pub mod documentos;
mod erro;
pub mod gerador;
mod rotas;

pub use rotas::servidor;
