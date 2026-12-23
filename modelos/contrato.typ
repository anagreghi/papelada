#import "base.typ": *
#set document(title: "Contrato de prestação de serviços", author: dados.contratado.nome, date: none)
#set page(paper: "a4", margin: (left: 24mm, right: 24mm, top: 22mm, bottom: 24mm),
  background: place(left + top, rect(width: 7mm, height: 100%, fill: marca)),
  footer: context {
    set text(font: sans, size: 8pt, fill: cinza)
    grid(columns: (1fr, auto), [Contrato nº #dados.numero], [#counter(page).display() de #counter(page).final().first()])
  })
#set text(font: serifa, size: 10.5pt, fill: tinta, lang: "pt", region: "br", number-type: "lining")
#set par(justify: true, leading: 0.7em, spacing: 0.95em)

#titulo(tamanho: 27pt)[#set par(leading: 0.35em, justify: false); Contrato de prestação \ de serviços]
#v(5mm)

#let parte(papel, p) = {
  set text(font: sans, size: 9.5pt)
  set par(justify: false, leading: 0.6em)
  text(size: 8.5pt, fill: destaque, weight: 600, papel)
  v(-1.5mm)
  text(size: 12pt, weight: 600, p.nome)
  v(-1.5mm)
  text(fill: cinza, contatos(p).join(linebreak()))
}
#grid(columns: (1fr, 1fr), column-gutter: 10mm,
  parte("Contratante", dados.contratante), parte("Contratada", dados.contratado))
#v(3mm)
#block(width: 100%, fill: suave, radius: 2mm, inset: 5mm, {
  set text(font: sans, size: 10pt)
  set par(justify: false)
  grid(columns: (1.2fr, 1fr, 1fr), column-gutter: 6mm,
    campo("Valor total", dados.total), campo("Início", dados.inicio), campo("Entrega final", dados.termino))
})
#v(2mm)

As partes identificadas acima combinam o seguinte:

#show heading: it => block(above: 1.7em, below: 0.75em, sticky: true,
  text(font: sans, size: 11pt, weight: 600, hyphenate: false, counter(heading).display("1.") + h(0.45em) + it.body))
#set heading(numbering: "1.")

= Serviço contratado
A parte contratada prestará à parte contratante o seguinte serviço: #dados.objeto.

= O que será entregue
#list(marker: text(fill: destaque)[•], indent: 1mm, body-indent: 2.5mm, spacing: 0.75em, ..dados.entregas)
#v(1mm)
O que não estiver nesta lista não faz parte deste contrato e depende de novo acordo por escrito.

= Prazo
O trabalho começa em #dados.inicio e termina em #dados.termino. Se a parte contratante atrasar o envio de materiais ou aprovações, o prazo final é prorrogado pelo mesmo número de dias.

= Valor e pagamento
O valor total é de #dados.total (#dados.total_extenso), pago assim:
#block(width: 100%, breakable: false, {
  set text(font: sans, size: 9.5pt, number-width: "tabular")
  table(columns: (1fr, auto), align: (left, right), stroke: (x: none, y: 0.5pt + suave.darken(12%)), inset: (x: 0pt, y: 6.5pt),
    ..dados.parcelas.map(p => (p.descricao, text(weight: 600, p.valor))).flatten())
})
Em caso de atraso, incidem multa de 2% sobre a parcela vencida e juros de 1% ao mês, proporcionais aos dias de atraso.

= Revisões
#if dados.revisoes == 0 [O valor não inclui rodadas de revisão.] else if dados.revisoes == 1 [O valor inclui uma rodada de revisão por entrega.] else [O valor inclui #dados.revisoes rodadas de revisão por entrega.]
Alterações além desse limite, ou que mudem o serviço contratado, são orçadas à parte.

= Responsabilidades
A parte contratada executa o serviço com zelo e informa o andamento sempre que solicitada. A parte contratante fornece informações, materiais e acessos necessários e responde aos pedidos de aprovação em prazo razoável.

= Direitos autorais
Após o pagamento integral, os direitos patrimoniais sobre as entregas finais passam à parte contratante, nos termos da Lei nº 9.610/1998. Materiais de terceiros seguem as próprias licenças. A parte contratada pode mostrar o trabalho em seu portfólio, salvo pedido em contrário por escrito.

= Confidencialidade e dados pessoais
As partes mantêm em sigilo as informações reservadas a que tiverem acesso e tratam dados pessoais apenas para cumprir este contrato, conforme a Lei nº 13.709/2018 (LGPD).

= Encerramento antecipado
Qualquer das partes pode encerrar este contrato com aviso por escrito de #dados.aviso_dias dias. Nesse caso, a parte contratante paga o trabalho realizado até a data do encerramento, e valores pagos a mais são devolvidos.

= Ausência de vínculo
A parte contratada atua com autonomia. Este contrato não cria vínculo de emprego, sociedade ou representação entre as partes.

= Foro
Fica eleito o foro da comarca de #dados.foro para resolver questões deste contrato.

#block(breakable: false, width: 100%, above: 2.2em, {
  [#dados.cidade, #dados.data.]
  v(17mm)
  set text(font: sans, size: 9.5pt)
  set par(justify: false)
  grid(columns: (1fr, 1fr), column-gutter: 12mm,
    { assinatura(dados.contratante); v(-2mm); text(size: 8.5pt, fill: cinza)[Contratante] },
    { assinatura(dados.contratado); v(-2mm); text(size: 8.5pt, fill: cinza)[Contratada] })
})
