//! Testes pela porta da frente: pedido HTTP entra, PDF ou erro sai.

use axum::{
    body::{Body, to_bytes},
    http::{Request, Response, StatusCode},
};
use serde_json::{Value, json};
use tower::ServiceExt;

fn exemplo(tipo: &str) -> Value {
    serde_json::from_str(match tipo {
        "recibos" => include_str!("../exemplos/recibo.json"),
        "propostas" => include_str!("../exemplos/proposta.json"),
        "contratos" => include_str!("../exemplos/contrato.json"),
        _ => unreachable!(),
    })
    .unwrap()
}

async fn enviar(caminho: &str, corpo: impl Into<Body>) -> Response<Body> {
    let pedido = Request::post(caminho)
        .header("content-type", "application/json")
        .body(corpo.into())
        .unwrap();
    papelada::servidor().oneshot(pedido).await.unwrap()
}

async fn bytes(r: Response<Body>) -> Vec<u8> {
    to_bytes(r.into_body(), usize::MAX).await.unwrap().to_vec()
}

async fn campos_errados(caminho: &str, corpo: Value) -> Vec<String> {
    let r = enviar(caminho, corpo.to_string()).await;
    assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let v: Value = serde_json::from_slice(&bytes(r).await).unwrap();
    v["campos"].as_array().unwrap().iter().map(|c| c["campo"].as_str().unwrap().into()).collect()
}

#[tokio::test]
async fn os_tres_exemplos_viram_pdf() {
    for (tipo, arquivo, paginas) in [
        ("recibos", "recibo-0042.pdf", "1"),
        ("propostas", "proposta-018.pdf", "2"),
        ("contratos", "contrato-018.pdf", "2"),
    ] {
        let r = enviar(&format!("/v1/{tipo}"), exemplo(tipo).to_string()).await;
        assert_eq!(r.status(), StatusCode::OK, "{tipo}");
        assert_eq!(r.headers()["content-type"], "application/pdf");
        assert_eq!(r.headers()["x-total-paginas"], paginas, "{tipo}");
        assert!(r.headers()["content-disposition"].to_str().unwrap().contains(arquivo));
        assert!(bytes(r).await.starts_with(b"%PDF-"));
    }
}

#[tokio::test]
async fn previa_em_imagem_e_pagina_que_nao_existe() {
    let corpo = exemplo("recibos").to_string();
    let r = enviar("/v1/recibos?formato=png", corpo.clone()).await;
    assert_eq!(r.headers()["content-type"], "image/png");
    assert!(bytes(r).await.starts_with(b"\x89PNG"));
    for pagina in [0, 2] {
        let r = enviar(&format!("/v1/recibos?formato=png&pagina={pagina}"), corpo.clone()).await;
        assert_eq!(r.status(), StatusCode::NOT_FOUND);
    }
}

#[tokio::test]
async fn erros_listam_todos_os_campos_de_uma_vez() {
    let mut recibo = exemplo("recibos");
    recibo["valor_centavos"] = json!(0);
    recibo["emitente"]["nome"] = json!("  ");
    recibo["pagador"]["documento"] = json!("123.456.789-00");
    recibo["cor"] = json!("vermelho");
    let mut campos = campos_errados("/v1/recibos", recibo).await;
    campos.sort();
    assert_eq!(campos, ["cor", "emitente.nome", "pagador.documento", "valor_centavos"]);
}

#[tokio::test]
async fn regras_de_proposta_e_contrato() {
    let mut proposta = exemplo("propostas");
    proposta["validade"] = json!("2020-01-01");
    proposta["etapas"] = json!([]);
    proposta["itens"][1]["quantidade"] = json!(0);
    let campos = campos_errados("/v1/propostas", proposta).await;
    assert_eq!(campos, ["etapas", "validade", "itens[1].quantidade"]);

    let mut contrato = exemplo("contratos");
    contrato["termino"] = json!("2020-01-01");
    contrato["contratante"]["documento"] = Value::Null;
    let campos = campos_errados("/v1/contratos", contrato).await;
    assert_eq!(campos, ["termino", "contratante.documento"]);
}

#[tokio::test]
async fn numeros_enormes_nao_derrubam_o_servidor() {
    let mut proposta = exemplo("propostas");
    for item in proposta["itens"].as_array_mut().unwrap() {
        item["quantidade"] = json!(u32::MAX);
        item["valor_unitario_centavos"] = json!(i64::MAX);
    }
    assert!(campos_errados("/v1/propostas", proposta).await.contains(&"itens".to_owned()));
    let mut recibo = exemplo("recibos");
    recibo["valor_centavos"] = json!(i64::MIN);
    assert_eq!(campos_errados("/v1/recibos", recibo).await, ["valor_centavos"]);
}

#[tokio::test]
async fn texto_do_usuario_nunca_vira_codigo() {
    // Se o texto fosse interpretado, estes pedidos falhariam ou leriam arquivos.
    let mut recibo = exemplo("recibos");
    recibo["emitente"]["nome"] = json!("#panic(\"x\") *a* $x$ \"] }");
    recibo["referente_a"] = json!("#read(\"/etc/passwd\") <b>oi</b> \\ @ref");
    assert_eq!(enviar("/v1/recibos", recibo.to_string()).await.status(), StatusCode::OK);
}

#[tokio::test]
async fn pedidos_mal_formados_recebem_erro_em_json() {
    for corpo in ["{", "{}", "[]", r#"{"numero": 1}"#] {
        let r = enviar("/v1/recibos", corpo).await;
        assert!(r.status().is_client_error());
        let v: Value = serde_json::from_slice(&bytes(r).await).unwrap();
        assert!(v["erro"].is_string());
    }
    let r = enviar("/v1/recibos", vec![b' '; 300 * 1024]).await;
    assert_eq!(r.status(), StatusCode::PAYLOAD_TOO_LARGE);
    let r = enviar("/v1/recibos?formato=docx", exemplo("recibos").to_string()).await;
    assert_eq!(r.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn pagina_e_documentacao_abrem() {
    for caminho in [
        "/",
        "/pagina.css",
        "/pagina.js",
        "/openapi.json",
        "/docs/",
        "/v1/exemplos/recibo",
        "/saude",
    ] {
        let pedido = Request::get(caminho).body(Body::empty()).unwrap();
        let r = papelada::servidor().oneshot(pedido).await.unwrap();
        assert_eq!(r.status(), StatusCode::OK, "{caminho}");
        assert!(r.headers().contains_key("content-security-policy"));
    }
}
