//! Erros da API, sempre em JSON e em português.

use axum::{
    Json,
    extract::rejection::{JsonRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

/// Um campo que precisa ser corrigido.
#[derive(Debug, Serialize, ToSchema)]
pub struct Campo {
    /// Caminho do campo no JSON, como `itens[0].quantidade`.
    pub campo: String,
    pub problema: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CorpoErro {
    pub erro: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub campos: Vec<Campo>,
}

#[derive(Debug)]
pub enum Erro {
    CamposInvalidos(Vec<Campo>),
    Pedido(StatusCode, String),
    PaginaInexistente { total: usize },
    Ocupado,
    Interno,
}

impl From<JsonRejection> for Erro {
    fn from(r: JsonRejection) -> Self {
        let texto = match r.status() {
            StatusCode::PAYLOAD_TOO_LARGE => "O pedido passa do limite de 256 KB.".into(),
            StatusCode::UNSUPPORTED_MEDIA_TYPE => {
                "Envie o cabeçalho Content-Type: application/json.".into()
            }
            _ => format!("O JSON não pôde ser lido. Detalhe técnico: {}", r.body_text()),
        };
        Self::Pedido(r.status(), texto)
    }
}

impl From<QueryRejection> for Erro {
    fn from(r: QueryRejection) -> Self {
        let texto = "Em \"formato\" use pdf ou png; em \"pagina\", um número a partir de 1.";
        Self::Pedido(r.status(), texto.into())
    }
}

impl IntoResponse for Erro {
    fn into_response(self) -> Response {
        let (status, erro, campos) = match self {
            Self::CamposInvalidos(campos) => {
                (StatusCode::UNPROCESSABLE_ENTITY, "Corrija os campos indicados.".into(), campos)
            }
            Self::Pedido(status, texto) => (status, texto, vec![]),
            Self::PaginaInexistente { total } => {
                (StatusCode::NOT_FOUND, format!("O documento vai da página 1 à {total}."), vec![])
            }
            Self::Ocupado => (
                StatusCode::SERVICE_UNAVAILABLE,
                "Há muitos documentos sendo gerados. Tente de novo em alguns segundos.".into(),
                vec![],
            ),
            Self::Interno => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Não foi possível gerar o documento.".into(),
                vec![],
            ),
        };
        (status, Json(CorpoErro { erro, campos })).into_response()
    }
}
