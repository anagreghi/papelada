#import "base.typ": *
#set document(title: "Recibo " + dados.numero, author: dados.emitente.nome, date: none)
#set text(font: sans, size: 9.5pt, fill: tinta, lang: "pt", region: "br", number-type: "lining")

// O canhoto à esquerda vem dos talões de recibo: fica com quem emitiu.
#let canhoto = 52mm
#set page(width: 210mm, height: 148mm, margin: (left: canhoto + 13mm, right: 14mm, y: 13mm),
  background: {
    place(left + top, rect(width: canhoto, height: 100%, fill: marca))
    place(left + top, dx: canhoto, line(start: (0pt, 0pt), end: (0pt, 148mm),
      stroke: (paint: white, thickness: 3.2pt, dash: (0pt, 7pt), cap: "round")))
    place(left + top, block(width: canhoto, height: 100%, inset: (left: 9mm, right: 8mm, y: 13mm), {
      set text(fill: sobre-marca)
      set par(leading: 0.5em)
      titulo(cor: sobre-marca, tamanho: 13pt)[Nº #dados.numero]
      v(1fr)
      stack(spacing: 13pt,
        campo(cor: sobre-marca, "Recebido de", dados.pagador.nome),
        campo(cor: sobre-marca, "Referente a", dados.referente_a),
        campo(cor: sobre-marca, "Data", dados.data_curta),
        campo(cor: sobre-marca, "Valor", dados.valor))
    }))
  })

#grid(columns: (1fr, auto), align: (left + horizon, right + horizon),
  titulo(tamanho: 27pt)[Recibo],
  titulo(tamanho: if dados.valor.len() > 15 { 17pt } else { 22pt }, cor: destaque, dados.valor))

#v(1fr)
#{
  set text(font: serifa, size: if dados.referente_a.len() > 160 { 11pt } else { 14pt })
  set par(leading: 0.68em)
  [Recebi de *#dados.pagador.nome*#if dados.pagador.documento != none [, #dados.pagador.documento], a
  quantia de *#dados.valor_extenso*, referente a #dados.referente_a.]
  if dados.forma_pagamento != none [ Pagamento feito por #dados.forma_pagamento.]
}
#v(1fr)
#text(font: serifa, size: 11pt)[#dados.cidade, #dados.data.]
#v(12mm)
#grid(columns: (1.15fr, 1fr), column-gutter: 9mm, align: bottom,
  assinatura(dados.emitente),
  align(right + bottom, text(size: 8.5pt, fill: cinza, contatos(dados.emitente).slice(if dados.emitente.documento != none { 1 } else { 0 }).join(linebreak()))))
