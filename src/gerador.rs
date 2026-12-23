//! Transforma um modelo Typst mais os dados do documento em PDF ou PNG.
//!
//! Tudo fica na memória: modelos e fontes vão dentro do executável, e o modelo só
//! enxerga os arquivos listados aqui. Os dados entram como JSON, nunca como código
//! Typst, então um texto digitado pelo usuário não consegue executar nada.

use std::sync::LazyLock;

use typst::{
    Library, LibraryExt, World,
    diag::{FileError, FileResult},
    foundations::{Bytes, Datetime, Duration},
    syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot},
    text::{Font, FontBook},
    utils::LazyHash,
};
use typst_layout::PagedDocument;

const FONTES: [&[u8]; 5] = [
    include_bytes!("../fontes/Archivo-Regular.ttf"),
    include_bytes!("../fontes/Archivo-SemiBold.ttf"),
    include_bytes!("../fontes/ArchivoSemiExpanded-ExtraBold.ttf"),
    include_bytes!("../fontes/SourceSerif4-Regular.ttf"),
    include_bytes!("../fontes/SourceSerif4-SemiBold.ttf"),
];

/// Largura, em pixels, das imagens de prévia.
const LARGURA_PREVIA: f64 = 1000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modelo {
    Recibo,
    Proposta,
    Contrato,
}

struct Base {
    biblioteca: LazyHash<Library>,
    catalogo: LazyHash<FontBook>,
    fontes: Vec<Font>,
    comum: Source,
    recibo: Source,
    proposta: Source,
    contrato: Source,
    dados: FileId,
}

fn arquivo(nome: &str) -> FileId {
    let caminho = VirtualPath::new(nome).expect("nome de arquivo fixo e válido");
    RootedPath::new(VirtualRoot::Project, caminho).intern()
}

static BASE: LazyLock<Base> = LazyLock::new(|| {
    let fontes: Vec<Font> =
        FONTES.iter().flat_map(|dados| Font::iter(Bytes::new(*dados))).collect();
    let fonte = |nome: &str, texto: &str| Source::new(arquivo(nome), texto.to_owned());
    Base {
        biblioteca: LazyHash::new(Library::default()),
        catalogo: LazyHash::new(FontBook::from_fonts(&fontes)),
        fontes,
        comum: fonte("base.typ", include_str!("../modelos/base.typ")),
        recibo: fonte("recibo.typ", include_str!("../modelos/recibo.typ")),
        proposta: fonte("proposta.typ", include_str!("../modelos/proposta.typ")),
        contrato: fonte("contrato.typ", include_str!("../modelos/contrato.typ")),
        dados: arquivo("dados.json"),
    }
});

struct Mundo {
    principal: &'static Source,
    dados: Bytes,
}

impl World for Mundo {
    fn library(&self) -> &LazyHash<Library> {
        &BASE.biblioteca
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &BASE.catalogo
    }

    fn main(&self) -> FileId {
        self.principal.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        [self.principal, &BASE.comum]
            .into_iter()
            .find(|s| s.id() == id)
            .cloned()
            .ok_or(FileError::AccessDenied)
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == BASE.dados { Ok(self.dados.clone()) } else { Err(FileError::AccessDenied) }
    }

    fn font(&self, indice: usize) -> Option<Font> {
        BASE.fontes.get(indice).cloned()
    }

    fn today(&self, _: Option<Duration>) -> Option<Datetime> {
        None
    }
}

#[derive(Debug, thiserror::Error)]
#[error("falha ao montar o documento: {0}")]
pub struct FalhaNoGerador(String);

/// Documento já diagramado, pronto para virar PDF ou imagem.
pub struct Documento(PagedDocument);

impl Documento {
    pub fn montar(modelo: Modelo, dados: &impl serde::Serialize) -> Result<Self, FalhaNoGerador> {
        let json = serde_json::to_vec(dados).map_err(|e| FalhaNoGerador(e.to_string()))?;
        let mundo = Mundo {
            principal: match modelo {
                Modelo::Recibo => &BASE.recibo,
                Modelo::Proposta => &BASE.proposta,
                Modelo::Contrato => &BASE.contrato,
            },
            dados: Bytes::new(json),
        };
        let resultado = typst::compile::<PagedDocument>(&mundo);
        // O Typst guarda resultados entre chamadas. Sem esta limpeza, a memória do
        // servidor cresceria a cada documento diferente.
        comemo::evict(5);
        resultado.output.map(Self).map_err(|e| {
            let mensagens: Vec<_> = e.iter().map(|d| d.message.to_string()).collect();
            FalhaNoGerador(mensagens.join("; "))
        })
    }

    pub fn paginas(&self) -> usize {
        self.0.pages().len()
    }

    pub fn pdf(&self) -> Result<Vec<u8>, FalhaNoGerador> {
        typst_pdf::pdf(&self.0, &typst_pdf::PdfOptions::default()).map_err(|e| {
            let mensagens: Vec<_> = e.iter().map(|d| d.message.to_string()).collect();
            FalhaNoGerador(mensagens.join("; "))
        })
    }

    /// Imagem de uma página, contando a partir de 1. `None` se a página não existe.
    pub fn png(&self, pagina: usize) -> Option<Result<Vec<u8>, FalhaNoGerador>> {
        let pagina = self.0.pages().get(pagina.checked_sub(1)?)?;
        let opcoes = typst_render::RenderOptions {
            pixel_per_pt: (LARGURA_PREVIA / pagina.frame.width().to_pt()).into(),
            ..Default::default()
        };
        let imagem = typst_render::render(pagina, &opcoes);
        Some(imagem.encode_png().map_err(|e| FalhaNoGerador(e.to_string())))
    }
}
