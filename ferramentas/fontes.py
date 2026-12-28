"""As fontes dos programas: de onde vem a versão nova de cada um, sem passar pelo eng_luncher.

Um programa de `catalogo/programas.json` com o campo `fonte` não tem a versão escrita à mão: ela vem do
`versoes.json` que o repositório do programa publica (o ENG-CLAUDE grava o dele a cada `publicar-instaladores.sh`).
O `versoes.json` diz, por id, a versão, o nome do arquivo, o SHA-256, o tamanho e o endereço público:

    {"formato": 1, "programas": {"eng-erp": {"versao": "1.26.1", "arquivo": "EngERP-setup.exe",
     "sha256": "…", "tamanho": 13548497, "url": "https://raw.githubusercontent.com/…/EngERP-setup.exe"}}}

Usado por `atualizar.py` (o fluxo automático, a cada 30 minutos) e por `publicar.py` (a publicação à mão), para os
dois darem sempre a mesma versão.
"""

import hashlib
import json
import urllib.request
from pathlib import Path

# o formato do versoes.json que este arquivo entende
FORMATO_DA_FONTE = 1


class FonteInvalida(Exception):
    """O versoes.json não serve: formato, programa ou campo faltando."""


def sha256(caminho: Path) -> str:
    """SHA-256 em hexadecimal minúsculo, lendo em pedaços (arquivos grandes)."""
    h = hashlib.sha256()
    with caminho.open("rb") as f:
        for pedaco in iter(lambda: f.read(1 << 20), b""):
            h.update(pedaco)
    return h.hexdigest()


def ler_url(url: str) -> bytes:
    """O conteúdo de um endereço público (sem cache do lado de cá)."""
    pedido = urllib.request.Request(url, headers={"User-Agent": "eng-launcher-catalogo", "Cache-Control": "no-cache"})
    with urllib.request.urlopen(pedido, timeout=120) as r:
        return r.read()


def item_da_fonte(manifesto: dict, ident: str, origem: str) -> dict:
    """O programa `ident` no versoes.json, conferido (os campos que o catálogo precisa)."""
    if manifesto.get("formato") != FORMATO_DA_FONTE:
        raise FonteInvalida(f"{origem}: formato {manifesto.get('formato')!r}, esperado {FORMATO_DA_FONTE}")
    item = manifesto.get("programas", {}).get(ident)
    if not item:
        raise FonteInvalida(f"{origem}: não tem o programa {ident!r}")
    for campo in ("versao", "sha256", "url"):
        if not item.get(campo):
            raise FonteInvalida(f"{origem}: o programa {ident!r} está sem {campo!r}")
    if len(item["sha256"]) != 64:
        raise FonteInvalida(f"{origem}: o SHA-256 de {ident!r} não tem 64 caracteres")
    return item


class Fontes:
    """Lê cada versoes.json uma vez só (vários programas vêm do mesmo); `ler` pode ser trocado no teste."""

    def __init__(self, ler=ler_url):
        self._ler = ler
        self._lidos: dict[str, dict] = {}

    def item(self, fonte: dict) -> dict:
        """O programa da fonte `{"manifesto": url, "id": id}`."""
        url = fonte["manifesto"]
        if url not in self._lidos:
            self._lidos[url] = json.loads(self._ler(url))
        return item_da_fonte(self._lidos[url], fonte["id"], url)

    def baixar(self, item: dict, destino: Path) -> None:
        """Baixa o arquivo do programa e confere o SHA-256 da fonte. Diferente: a fonte foi publicada no meio do
        caminho (o versoes.json e o arquivo são de envios diferentes); nada é usado e a próxima rodada tenta de novo."""
        dados = self._ler(item["url"])
        if hashlib.sha256(dados).hexdigest() != item["sha256"]:
            raise FonteInvalida(f"{item['url']}: o SHA-256 não bate com o versoes.json (publicado agora?)")
        destino.write_bytes(dados)


def aplicar(programa: dict, fontes: Fontes) -> dict | None:
    """Põe no programa a versão da fonte e devolve o item da fonte (ou None, se o programa não tem fonte)."""
    if "fonte" not in programa:
        return None
    item = fontes.item(programa["fonte"])
    programa["versao"] = item["versao"]
    return item
