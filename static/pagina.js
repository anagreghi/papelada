const CORES = [
  ["#a80f3c", "Carmim"], ["#12664f", "Verde"], ["#1f4bb8", "Azul"], ["#f2b705", "Amarelo"], ["#2b2530", "Grafite"],
];
const TIPOS = {
  recibo: { nome: "Recibo", rota: "/v1/recibos" },
  proposta: { nome: "Proposta", rota: "/v1/propostas" },
  contrato: { nome: "Contrato", rota: "/v1/contratos" },
};
const $ = (seletor, raiz = document) => raiz.querySelector(seletor);
const campos = Object.fromEntries(["empresa", "valor", "cliente", "servico"].map((id) => [id, $(`#${id}`)]));
const aviso = $("#aviso");
const exemplos = {};
const papeis = {};
let cor = CORES[0][0];

/* Valor */
const emReais = (centavos) =>
  (centavos / 100).toLocaleString("pt-BR", { style: "currency", currency: "BRL" });
/** "4.800", "4800,5" e "R$ 4.800,50" viram centavos; texto sem sentido vira null. */
function centavos(texto) {
  const limpo = texto.replace(/[R$\s\u00a0]/g, "");
  if (!/^(\d{1,3}(\.\d{3})+|\d+)(,\d{1,2})?$/.test(limpo)) return null;
  const total = Math.round(Number(limpo.replaceAll(".", "").replace(",", ".")) * 100);
  return total >= 100 && total <= 99_999_999_999 ? total : null;
}

/* Pedidos: partem dos exemplos da API e recebem o que está na frase. */
function pedidos() {
  const empresa = campos.empresa.value.trim();
  const cliente = campos.cliente.value.trim();
  const servico = campos.servico.value.trim().replace(/\s+/g, " ");
  const total = centavos(campos.valor.value);
  if (!empresa || !cliente || !servico) return "Preencha todos os espaços da frase para atualizar os PDFs.";
  if (total === null) return "Escreva um valor a partir de R$ 1,00, como 4.800,00.";

  const { recibo, proposta, contrato } = structuredClone(exemplos);
  for (const d of [recibo, proposta, contrato]) d.cor = cor;
  for (const p of [recibo.emitente, proposta.emitente, contrato.contratado]) p.nome = empresa;
  for (const p of [recibo.pagador, proposta.cliente, contrato.contratante]) p.nome = cliente;

  recibo.valor_centavos = total;
  recibo.referente_a = servico;

  proposta.titulo = servico[0].toUpperCase() + servico.slice(1);
  const mes = Math.max(1, Math.round(total / 16));
  const plano = Math.max(1, Math.round(total / 6));
  proposta.itens[0].valor_unitario_centavos = plano;
  proposta.itens[2].valor_unitario_centavos = mes;
  proposta.itens[1].valor_unitario_centavos = total - plano - mes * proposta.itens[2].quantidade;

  contrato.objeto = servico;
  const entrada = Math.floor(total / 2);
  contrato.parcelas[0].valor_centavos = entrada;
  contrato.parcelas[1].valor_centavos = total - entrada;
  return { recibo, proposta, contrato };
}

async function pedir(tipo, dados, consulta = "", opcoes = {}) {
  const resposta = await fetch(TIPOS[tipo].rota + consulta, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(dados),
    ...opcoes,
  });
  if (!resposta.ok) {
    const corpo = await resposta.json().catch(() => null);
    throw new Error(corpo?.campos?.[0]?.problema ?? corpo?.erro ?? "Não foi possível gerar o PDF. Tente de novo.");
  }
  return resposta;
}

async function desenhar(tipo) {
  const papel = papeis[tipo];
  papel.controle?.abort();
  const controle = (papel.controle = new AbortController());
  try {
    const resposta = await pedir(tipo, papel.dados, `?formato=png&pagina=${papel.pagina}`, { signal: controle.signal });
    papel.total = Number(resposta.headers.get("x-total-paginas"));
    const url = URL.createObjectURL(await resposta.blob());
    if (controle.signal.aborted) return URL.revokeObjectURL(url);
    const anterior = papel.img.src;
    papel.img.src = url;
    papel.img.alt = `${TIPOS[tipo].nome}, página ${papel.pagina} de ${papel.total}`;
    await papel.img.decode().catch(() => {});
    if (anterior.startsWith("blob:")) URL.revokeObjectURL(anterior);
    papel.contagem.textContent = `${papel.pagina} de ${papel.total}`;
    papel.paginas.hidden = papel.total === 1;
    papel.anterior.disabled = papel.pagina <= 1;
    papel.proxima.disabled = papel.pagina >= papel.total;
    papel.baixar.disabled = false;
  } catch (erro) {
    if (erro.name === "AbortError") return;
    // O texto mudou e o documento encolheu: volta para a primeira página.
    if (papel.pagina > 1) {
      papel.pagina = 1;
      return desenhar(tipo);
    }
    aviso.textContent = erro.message;
  }
}

function atualizar() {
  const novos = pedidos();
  campos.valor.setAttribute("aria-invalid", centavos(campos.valor.value) === null);
  for (const id of ["empresa", "cliente", "servico"]) campos[id].setAttribute("aria-invalid", !campos[id].value.trim());
  if (typeof novos === "string") {
    aviso.textContent = novos;
    return;
  }
  aviso.textContent = "";
  for (const tipo in TIPOS) {
    papeis[tipo].dados = novos[tipo];
    desenhar(tipo);
  }
  $("#pedido").textContent =
    `curl ${location.origin}/v1/recibos \\\n  -H 'Content-Type: application/json' \\\n  -o recibo.pdf \\\n  -d @- <<'FIM'\n${JSON.stringify(novos.recibo, null, 2)}\nFIM`;
}

let espera;
const atualizarLogo = () => {
  clearTimeout(espera);
  espera = setTimeout(atualizar, 250);
};

/* Cores */
function luminancia(hex) {
  const [r, g, b] = [1, 3, 5].map((i) => {
    const c = parseInt(hex.slice(i, i + 2), 16) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}
function usarCor(nova) {
  cor = nova;
  const clara = 1.05 / (luminancia(nova) + 0.05) < 4.5;
  const estilo = document.documentElement.style;
  estilo.setProperty("--marca", nova);
  estilo.setProperty("--sobre", clara ? "#1f1b20" : "#fff");
  estilo.setProperty("--destaque", clara ? "#1f1b20" : nova);
  atualizarLogo();
}
function montarCores() {
  const caixa = $("#amostras");
  for (const [valor, nome] of CORES) {
    const rotulo = document.createElement("label");
    rotulo.style.setProperty("--c", valor);
    rotulo.title = nome;
    const opcao = Object.assign(document.createElement("input"), { type: "radio", name: "cor", checked: valor === cor });
    opcao.setAttribute("aria-label", nome);
    opcao.addEventListener("change", () => usarCor(valor));
    rotulo.append(opcao);
    caixa.append(rotulo);
  }
  const livre = document.createElement("label");
  livre.className = "livre";
  livre.title = "Escolher outra cor";
  const seletor = Object.assign(document.createElement("input"), { type: "color", value: cor });
  seletor.setAttribute("aria-label", "Escolher outra cor");
  seletor.addEventListener("input", () => {
    for (const opcao of caixa.querySelectorAll("[type=radio]")) opcao.checked = false;
    usarCor(seletor.value);
  });
  livre.append(seletor);
  caixa.append(livre);
}

/* Papéis */
function montarPapeis() {
  for (const artigo of document.querySelectorAll(".papel")) {
    const { tipo } = artigo.dataset;
    artigo.append($("#molde").content.cloneNode(true));
    $("h2", artigo).textContent = TIPOS[tipo].nome;
    if (tipo === "recibo") $("img", artigo).height = 705;
    const papel = (papeis[tipo] = {
      pagina: 1,
      total: 1,
      img: $("img", artigo),
      paginas: $(".paginas", artigo),
      contagem: $(".paginas span", artigo),
      anterior: $(".anterior", artigo),
      proxima: $(".proxima", artigo),
      baixar: $(".baixar", artigo),
    });
    papel.paginas.hidden = true;
    papel.baixar.disabled = true;
    const virar = (passo) => {
      const destino = papel.pagina + passo;
      if (destino < 1 || destino > papel.total) return;
      papel.pagina = destino;
      desenhar(tipo);
    };
    papel.anterior.addEventListener("click", () => virar(-1));
    papel.proxima.addEventListener("click", () => virar(1));
    papel.baixar.addEventListener("click", () => baixar(tipo));
  }
}
async function baixar(tipo) {
  try {
    const resposta = await pedir(tipo, papeis[tipo].dados);
    const url = URL.createObjectURL(await resposta.blob());
    const nome = /filename="([^"]+)"/.exec(resposta.headers.get("content-disposition") ?? "")?.[1];
    Object.assign(document.createElement("a"), { href: url, download: nome ?? `${tipo}.pdf` }).click();
    setTimeout(() => URL.revokeObjectURL(url), 60_000);
  } catch (erro) {
    aviso.textContent = erro.message;
  }
}

montarCores();
montarPapeis();
$("#frase").addEventListener("submit", (e) => e.preventDefault());
$("#frase").addEventListener("input", atualizarLogo);
campos.servico.addEventListener("keydown", (e) => {
  if (e.key === "Enter") e.preventDefault();
});
campos.valor.addEventListener("change", () => {
  const total = centavos(campos.valor.value);
  if (total !== null) campos.valor.value = emReais(total);
});
if (!CSS.supports("field-sizing", "content")) {
  // Navegadores sem field-sizing: mede o texto para a lacuna acompanhar.
  const regua = document.createElement("canvas").getContext("2d");
  const ajustar = () => {
    for (const campo of Object.values(campos)) {
      const { font, fontSize } = getComputedStyle(campo);
      regua.font = font;
      campo.style.width = `min(100%, ${regua.measureText(campo.value).width + parseFloat(fontSize) * 0.3}px)`;
    }
    campos.servico.style.height = "auto";
    campos.servico.style.height = `${campos.servico.scrollHeight}px`;
  };
  $("#frase").addEventListener("input", ajustar);
  campos.valor.addEventListener("change", ajustar);
  addEventListener("resize", ajustar);
  document.fonts.ready.then(ajustar);
}
try {
  await Promise.all(
    Object.keys(TIPOS).map(async (tipo) => (exemplos[tipo] = await (await fetch(`/v1/exemplos/${tipo}`)).json())),
  );
  atualizar();
} catch {
  aviso.textContent = "Não foi possível carregar os exemplos. Recarregue a página.";
}
