use std::{sync::Arc, time::Duration};

use axum::{
    Json, Router,
    extract::{
        DefaultBodyLimit, Query, State,
        rejection::{JsonRejection, QueryRejection},
    },
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use tokio::sync::Semaphore;
use tower_http::{set_header::SetResponseHeaderLayer, timeout::TimeoutLayer, trace::TraceLayer};
use utoipa::{IntoParams, OpenApi, ToSchema, openapi::RefOr};
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    documentos::{Contrato, Gerar, Proposta, Recibo},
    erro::{CorpoErro, Erro},
    gerador::Documento,
};

const CSP: &str = "default-src 'self'; img-src 'self' blob: data:; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'";

/// Montar um PDF ocupa um núcleo inteiro, então há um limite de quantos rodam juntos.
#[derive(Clone)]
struct Vagas(Arc<Semaphore>);

#[derive(Clone, Copy, Default, Deserialize, ToSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Formato {
    #[default]
    Pdf,
    Png,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
struct Opcoes {
    /// `pdf` traz o documento inteiro; `png`, a imagem de uma página.
    #[serde(default)]
    #[param(inline)]
    formato: Formato,
    /// Página da imagem, a partir de 1. Só vale para `png`.
    pagina: Option<usize>,
}

async fn gerar<D: Gerar>(
    State(vagas): State<Vagas>,
    opcoes: Result<Query<Opcoes>, QueryRejection>,
    corpo: Result<Json<D>, JsonRejection>,
) -> Result<Response, Erro> {
    let Query(opcoes) = opcoes?;
    let Json(pedido) = corpo?;
    let dados = pedido.preparar().map_err(Erro::CamposInvalidos)?;
    let nome = pedido.nome_arquivo();

    let vaga = tokio::time::timeout(Duration::from_secs(5), vagas.0.acquire_owned())
        .await
        .map_err(|_| Erro::Ocupado)?
        .map_err(|_| Erro::Interno)?;

    tokio::task::spawn_blocking(move || {
        // A vaga só é devolvida quando o trabalho termina, mesmo se o cliente desistir.
        let _vaga = vaga;
        let interno = |e| {
            tracing::error!("{e}");
            Erro::Interno
        };
        let documento = Documento::montar(D::MODELO, &dados).map_err(interno)?;
        let total = documento.paginas();
        let (tipo, bytes) = match opcoes.formato {
            Formato::Pdf => ("application/pdf", documento.pdf()),
            Formato::Png => (
                "image/png",
                documento
                    .png(opcoes.pagina.unwrap_or(1))
                    .ok_or(Erro::PaginaInexistente { total })?,
            ),
        };
        let mut resposta =
            ([(header::CONTENT_TYPE, tipo)], bytes.map_err(interno)?).into_response();
        let cabecalhos = resposta.headers_mut();
        cabecalhos.insert("x-total-paginas", total.into());
        if opcoes.formato == Formato::Pdf
            && let Ok(valor) = HeaderValue::from_str(&format!("inline; filename=\"{nome}\""))
        {
            cabecalhos.insert(header::CONTENT_DISPOSITION, valor);
        }
        Ok(resposta)
    })
    .await
    .map_err(|e| {
        tracing::error!("o gerador parou: {e}");
        Erro::Interno
    })?
}

/// Declara uma rota de geração com a sua documentação.
macro_rules! rota {
    ($nome:ident, $tipo:ty, $caminho:literal, $resumo:literal) => {
        #[utoipa::path(
            post, path = $caminho, summary = $resumo, params(Opcoes), request_body = $tipo, tag = "Documentos",
            responses(
                (status = 200, description = "O documento. O cabeçalho `x-total-paginas` diz quantas páginas ele tem.", content_type = "application/pdf", body = Vec<u8>),
                (status = 422, description = "Há campos para corrigir", body = CorpoErro),
                (status = 503, description = "Muitos documentos ao mesmo tempo", body = CorpoErro),
            )
        )]
        async fn $nome(
            estado: State<Vagas>,
            opcoes: Result<Query<Opcoes>, QueryRejection>,
            corpo: Result<Json<$tipo>, JsonRejection>,
        ) -> Result<Response, Erro> {
            gerar(estado, opcoes, corpo).await
        }
    };
}
rota!(recibo, Recibo, "/v1/recibos", "Gerar recibo");
rota!(proposta, Proposta, "/v1/propostas", "Gerar proposta");
rota!(contrato, Contrato, "/v1/contratos", "Gerar contrato");

#[derive(OpenApi)]
#[openapi(
    info(title = "Papelada", description = "Recibos, propostas e contratos em PDF."),
    paths(recibo, proposta, contrato)
)]
struct Documentacao;

/// A documentação, já com os pedidos de exemplo preenchidos.
fn documentacao() -> utoipa::openapi::OpenApi {
    let mut api = Documentacao::openapi();
    for (caminho, exemplo) in [
        ("/v1/recibos", include_str!("../exemplos/recibo.json")),
        ("/v1/propostas", include_str!("../exemplos/proposta.json")),
        ("/v1/contratos", include_str!("../exemplos/contrato.json")),
    ] {
        let conteudo = api
            .paths
            .paths
            .get_mut(caminho)
            .and_then(|p| p.post.as_mut())
            .and_then(|o| o.request_body.as_mut())
            .and_then(|b| match b {
                RefOr::T(corpo) => corpo.content.get_mut("application/json"),
                RefOr::Ref(_) => None,
            });
        if let Some(RefOr::T(conteudo)) = conteudo {
            conteudo.example = serde_json::from_str(exemplo).ok();
        }
    }
    api
}

fn estatico(tipo: &'static str, corpo: &'static [u8]) -> axum::routing::MethodRouter<Vagas> {
    get(move || async move { ([(header::CONTENT_TYPE, tipo)], corpo) })
}

pub fn servidor() -> Router {
    let nucleos = std::thread::available_parallelism().map_or(2, usize::from);
    const JS: &str = "text/javascript; charset=utf-8";
    const JSON: &str = "application/json";
    macro_rules! arquivo {
        ($tipo:expr, $caminho:literal) => {
            estatico($tipo, include_bytes!(concat!("../", $caminho)))
        };
    }

    Router::new()
        .route("/", arquivo!("text/html; charset=utf-8", "static/index.html"))
        .route("/pagina.css", arquivo!("text/css; charset=utf-8", "static/pagina.css"))
        .route("/pagina.js", arquivo!(JS, "static/pagina.js"))
        .route("/fontes/regular.ttf", arquivo!("font/ttf", "fontes/Archivo-Regular.ttf"))
        .route("/fontes/semibold.ttf", arquivo!("font/ttf", "fontes/Archivo-SemiBold.ttf"))
        .route(
            "/fontes/extrabold.ttf",
            arquivo!("font/ttf", "fontes/ArchivoSemiExpanded-ExtraBold.ttf"),
        )
        .route("/v1/exemplos/recibo", arquivo!(JSON, "exemplos/recibo.json"))
        .route("/v1/exemplos/proposta", arquivo!(JSON, "exemplos/proposta.json"))
        .route("/v1/exemplos/contrato", arquivo!(JSON, "exemplos/contrato.json"))
        .route("/v1/recibos", post(recibo))
        .route("/v1/propostas", post(proposta))
        .route("/v1/contratos", post(contrato))
        .route("/saude", get(|| async { "ok" }))
        .with_state(Vagas(Arc::new(Semaphore::new(nucleos))))
        .merge(SwaggerUi::new("/docs").url("/openapi.json", documentacao()))
        .layer(DefaultBodyLimit::max(256 * 1024))
        .layer(TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(30)))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(CSP),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(TraceLayer::new_for_http())
}
