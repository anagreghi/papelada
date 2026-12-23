// Peças comuns aos três documentos.
#let dados = json("dados.json")
#let marca = rgb(dados.cores.marca)          // fundo na cor da marca
#let sobre-marca = rgb(dados.cores.sobre_marca) // texto em cima da cor da marca
#let destaque = rgb(dados.cores.destaque)    // cor da marca legível sobre branco
#let suave = rgb(dados.cores.suave)          // tom claro da marca
#let tinta = rgb("#1f1b20")
#let cinza = rgb("#5f5a61")

#let sans = "Archivo"
#let serifa = "Source Serif 4"

#let titulo(corpo, tamanho: 30pt, cor: tinta) = text(
  font: sans, weight: 800, size: tamanho, fill: cor, tracking: -0.015em, hyphenate: false, corpo,
)

// Rótulo pequeno em cima de um dado.
#let campo(rotulo, corpo, cor: tinta) = stack(
  spacing: 5pt,
  text(size: 8pt, fill: cor, rotulo),
  text(weight: 600, fill: cor, corpo),
)

#let contatos(p) = (p.documento, p.email, p.telefone, p.endereco).filter(x => x != none)

#let assinatura(p) = block(breakable: false, width: 100%, {
  line(length: 100%, stroke: 0.7pt + tinta)
  v(-5pt)
  text(weight: 600, p.nome)
  if p.documento != none { linebreak(); text(size: 0.88em, fill: cinza, p.documento) }
})
