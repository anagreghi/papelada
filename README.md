# Papelada

API em Rust que gera recibos, propostas comerciais e contratos em PDF. Você envia os dados em JSON e recebe o arquivo pronto, na cor da sua marca.

![Página de demonstração](docs/demo.png)

## Como rodar

Com Rust 1.94 ou mais novo:

```sh
cargo run --release
```

Ou com Docker:

```sh
docker build -t papelada . && docker run -p 3000:3000 papelada
```

Abra <http://localhost:3000>. A variável `PORT` muda a porta. Não há banco de dados nem serviço externo. A primeira compilação leva alguns minutos.

## Como usar

```sh
curl http://localhost:3000/v1/recibos \
  -H 'Content-Type: application/json' \
  -d @exemplos/recibo.json -o recibo.pdf
```

| Rota | O que faz |
| --- | --- |
| `POST /v1/recibos` | Recibo em A5, com canhoto |
| `POST /v1/propostas` | Proposta em A4, com capa, etapas e valores |
| `POST /v1/contratos` | Contrato de prestação de serviços em A4 |
| `GET /v1/exemplos/{recibo,proposta,contrato}` | Pedido de exemplo |
| `GET /docs/` | Documentação interativa (OpenAPI) |

Com `?formato=png&pagina=1`, as rotas de geração devolvem a imagem de uma página. O cabeçalho `x-total-paginas` diz quantas existem.

Quando algo está errado, a resposta lista todos os campos de uma vez:

```json
{
  "erro": "Corrija os campos indicados.",
  "campos": [
    { "campo": "pagador.documento", "problema": "CPF ou CNPJ inválido." }
  ]
}
```

## O que a API resolve

- Confere os dígitos de CPF e CNPJ, incluindo o CNPJ com letras, emitido desde julho de 2026.
- Escreve o valor por extenso em português.
- Soma itens e parcelas. O total nunca vem do pedido, então não há como divergir.
- Ajusta os tons da marca. Uma cor clara, como amarelo, recebe texto escuro.

## Decisões técnicas

- **[Typst](https://typst.app) embutido como biblioteca**, em vez de um navegador escondido convertendo HTML. O servidor é um executável só, com fontes e modelos dentro.
- **Dados nunca viram código.** O texto do usuário chega ao modelo como JSON, e o modelo só enxerga os arquivos do próprio programa.
- **Limite de trabalho simultâneo.** Cada PDF ocupa um núcleo. Pedidos além do limite esperam até 5 segundos e depois recebem `503`.
- **Valores em centavos inteiros**, para não haver erro de arredondamento.

## Testes

```sh
cargo test
```

## Limites desta versão

- Não há login, chave de acesso nem limite de pedidos por pessoa. Coloque um desses antes de abrir ao público.
- Nada é guardado: a API gera o arquivo e esquece os dados.
- O contrato é um modelo básico. Peça a revisão de um advogado antes de usar com clientes.

## Licenças

Código sob licença MIT. As fontes Archivo e Source Serif 4 usam a SIL Open Font License, incluída em `fontes/`.
