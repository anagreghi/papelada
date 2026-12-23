#import "base.typ": *
#set document(title: dados.titulo, author: dados.emitente.nome, date: none)
#set text(font: sans, size: 10.5pt, fill: tinta, lang: "pt", region: "br", number-type: "lining")
#set par(leading: 0.68em, spacing: 1em)

// Capa
#page(margin: 0mm, {
  grid(rows: (1fr, 74mm), columns: 100%,
    block(fill: marca, width: 100%, height: 100%, inset: (x: 18mm, top: 18mm, bottom: 16mm), {
      titulo(tamanho: 15pt, cor: sobre-marca, dados.emitente.nome)
      v(1fr)
      set par(leading: 0.32em)
      let n = dados.titulo.clusters().len()
      titulo(tamanho: if n > 70 { 34pt } else if n > 40 { 46pt } else { 58pt }, cor: sobre-marca, dados.titulo)
    }),
    block(fill: suave, width: 100%, height: 100%, inset: (x: 18mm, top: 14mm, bottom: 18mm), {
      text(size: 17pt)[Proposta para #text(weight: 600, dados.cliente.nome)]
      v(1fr)
      grid(columns: (1fr, 1fr, 1fr), column-gutter: 8mm,
        campo("Data", dados.data), campo("Válida até", dados.validade), campo("Proposta", "Nº " + dados.numero))
    }))
})

#set page(margin: (x: 18mm, top: 20mm, bottom: 22mm), footer: context {
  set text(size: 8pt, fill: cinza)
  grid(columns: (1fr, auto), dados.emitente.nome, [#counter(page).display() de #counter(page).final().first()])
})

#show heading.where(level: 1): it => titulo(tamanho: 17pt, it.body)
#let secao(nome, corpo) = {
  block(above: 12mm, below: 5mm, sticky: true, heading(level: 1, nome))
  corpo
}

#block(above: 0pt, heading(level: 1)[O projeto])
#v(1.5mm)
#text(font: serifa, size: 14pt, dados.resumo)

#secao[Etapas e prazos][
  // As barras mostram quando cada etapa começa e quanto dura.
  #let total = dados.total_dias
  #for (i, e) in dados.etapas.enumerate() {
    block(breakable: false, above: if i == 0 { 0pt } else { 5.5mm }, width: 100%, grid(
      columns: (1fr, 74mm), column-gutter: 9mm,
      {
        text(weight: 600, size: 11pt, e.nome)
        v(-1.5mm)
        text(fill: cinza, e.descricao)
      },
      {
        v(0.5mm)
        block(width: 100%, height: 5mm, fill: suave, radius: 2.5mm,
          place(left, dx: e.inicio / total * 100%,
            rect(width: e.dias / total * 100%, height: 100%, fill: marca, radius: 2.5mm)))
        v(-2mm)
        text(size: 8.5pt, fill: cinza, e.periodo)
      }))
  }
]

#secao[Investimento][
  #set text(number-width: "tabular")
  #table(columns: (1fr, auto, auto, auto), align: (left, right, right, right), stroke: none,
    inset: (x: 0pt, y: 7pt), column-gutter: 8mm,
    table.header(..("Item", "Qtd.", "Valor unitário", "Total").map(t => text(size: 8.5pt, fill: cinza, t))),
    table.hline(stroke: 0.7pt + tinta),
    ..dados.itens.map(i => (i.descricao, i.quantidade, i.unitario, text(weight: 600, i.total))).flatten())
  #v(-2mm)
  #block(breakable: false, width: 100%, fill: marca, radius: 3mm, inset: (x: 7mm, y: 6mm),
    grid(columns: (1fr, auto), align: horizon, column-gutter: 8mm,
      text(fill: sobre-marca, dados.pagamento),
      titulo(tamanho: 24pt, cor: sobre-marca, dados.total)))
]

#v(12mm)
#block(breakable: false, width: 100%)[
  #secao[Para começar][
    Se estiver de acordo, assine abaixo e devolva uma cópia até #dados.validade.
    #if dados.emitente.email != none or dados.emitente.telefone != none [Dúvidas? Fale com #dados.emitente.nome: #(dados.emitente.email, dados.emitente.telefone).filter(x => x != none).join(" ou ").]
    #v(16mm)
    #grid(columns: (1fr, 1fr), column-gutter: 12mm, assinatura(dados.cliente), assinatura(dados.emitente))
  ]
]
