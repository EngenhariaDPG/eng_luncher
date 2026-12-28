#!/usr/bin/env python3
"""Atualiza sozinho o catálogo do Eng Launcher quando um programa publica versão nova (o fluxo
`.github/workflows/atualizar-catalogo.yml` roda isto a cada 30 minutos e no botão "Run workflow").

Por que existe: o launcher instalado lê o `catalogo.json` da Release "instaladores". Antes, cada versão nova de um
programa pedia copiar o instalador para cá, trocar a versão à mão e rodar o `publicar.py`; sem isso, o launcher não
mostrava "Atualizar" e parecia que era preciso um launcher novo. Agora o programa com `fonte` (o ENG-CLAUDE) chega
sozinho: o fluxo lê o `versoes.json` do repositório dele, baixa o arquivo novo, confere o SHA-256 e refaz a Release.
Nenhum launcher novo é preciso: o formato do catálogo não muda.

Dois passos (o segundo só quando há novidade, para não baixar ~70 MB a cada meia hora):
  python3 ferramentas/atualizar.py conferir --catalogo atual/catalogo.json      → imprime mudou=true|false
  python3 ferramentas/atualizar.py montar --atual atual --saida publicar          → a pasta da Release nova

`atual` é a Release de agora baixada inteira (os arquivos dos programas sem fonte, como o Eng LaTeX e o
EngLauncher.zip, vão do jeito que estão). O programa externo sem fonte (o Eng HVAC) continua com o SHA-256 publicado;
se a versão dele mudar à mão em programas.json, o fluxo para e pede o publicar.py (o arquivo tem 317 MB).
"""

import argparse
import json
import shutil
import sys
from pathlib import Path

import fontes
from publicar import FLUXO, FONTE, montar_catalogo, versoes_md

# os arquivos da Release que não são de programa
NAO_SAO_PROGRAMA = {"catalogo.json", "VERSOES.md"}


def ler_json(caminho: Path) -> dict:
    return json.loads(caminho.read_text(encoding="utf-8"))


def programas_de(catalogo: dict) -> dict:
    """Os programas do catálogo por id."""
    return {p["id"]: p for p in catalogo.get("programas", [])}


def novidades(fonte: dict, publicado: dict, lidas: fontes.Fontes) -> list[str]:
    """Os programas com fonte cuja versão ou SHA-256 é outro no versoes.json ("eng-erp 1.26.0 → 1.26.1")."""
    pub = programas_de(publicado)
    lista = []
    for p in fonte["programas"]:
        if "fonte" not in p:
            continue
        item = lidas.item(p["fonte"])
        antes = pub.get(p["id"], {})
        if antes.get("versao") != item["versao"] or antes.get("sha256") != item["sha256"]:
            lista.append(f"{p['id']} {antes.get('versao', '—')} → {item['versao']}")
    return lista


def preparar(fonte: dict, publicado: dict, atual: Path, lidas: fontes.Fontes) -> None:
    """Deixa em `atual` o arquivo de cada programa e na fonte a versão de cada um, como o montar_catalogo pede."""
    pub = programas_de(publicado)
    for p in fonte["programas"]:
        if p["tipo"] == "em_breve":
            continue
        item = fontes.aplicar(p, lidas)
        if item:
            destino = atual / p["arquivo"]
            if not destino.is_file() or fontes.sha256(destino) != item["sha256"]:
                print(f"baixando {p['id']} {item['versao']}")
                lidas.baixar(item, destino)
        elif "url_externa" in p:
            antes = pub.get(p["id"])
            if not antes or antes.get("versao") != p["versao"]:
                sys.exit(f"{p['id']}: a versão mudou em programas.json; publique com ferramentas/publicar.py")
            # o arquivo externo não é baixado: vale o SHA-256 que já está publicado
            p["_sha256"], p["_tamanho"] = antes["sha256"], antes.get("tamanho")


def montar(atual: Path, saida: Path, lidas: fontes.Fontes) -> dict:
    """Monta em `saida` a Release nova: os arquivos, o catálogo, as notas e o fluxo (como o publicar.py)."""
    fonte = ler_json(FONTE)
    publicado = ler_json(atual / "catalogo.json")
    preparar(fonte, publicado, atual, lidas)
    catalogo, copiar = montar_catalogo(fonte, atual)
    # o que estava na Release e não é programa do catálogo (o EngLauncher.zip) vai junto
    usados = {c.name for c in copiar} | NAO_SAO_PROGRAMA
    extras = [f for f in sorted(atual.iterdir()) if f.is_file() and f.name not in usados]
    if saida.exists():
        shutil.rmtree(saida)
    (saida / ".github" / "workflows").mkdir(parents=True)
    for arquivo in copiar + extras:
        shutil.copy2(arquivo, saida / arquivo.name)
    (saida / "catalogo.json").write_text(json.dumps(catalogo, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    (saida / "VERSOES.md").write_text(versoes_md(catalogo), encoding="utf-8")
    shutil.copy2(FLUXO, saida / ".github" / "workflows" / "release.yml")
    return catalogo


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    passos = ap.add_subparsers(dest="passo", required=True)
    c = passos.add_parser("conferir", help="diz se alguma fonte tem versão nova")
    c.add_argument("--catalogo", required=True, type=Path, help="o catalogo.json publicado agora")
    m = passos.add_parser("montar", help="monta a pasta da Release nova")
    m.add_argument("--atual", required=True, type=Path, help="a Release de agora, baixada inteira")
    m.add_argument("--saida", required=True, type=Path, help="a pasta da Release nova")
    a = ap.parse_args()
    lidas = fontes.Fontes()
    try:
        if a.passo == "conferir":
            lista = novidades(ler_json(FONTE), ler_json(a.catalogo), lidas)
            # as novidades vão para o erro padrão: a saída padrão é lida pelo fluxo como "nome=valor"
            for linha in lista:
                print(f"novidade: {linha}", file=sys.stderr)
            print(f"mudou={'true' if lista else 'false'}")
        else:
            catalogo = montar(a.atual, a.saida, lidas)
            resumo = ", ".join(f"{p['nome']} {p['versao']}" for p in catalogo["programas"] if p["tipo"] != "em_breve")
            print(f"Release pronta em {a.saida}: {resumo}")
    except fontes.FonteInvalida as e:
        # a fonte no meio de uma publicação ou com defeito: nada vai para o ar; a próxima rodada tenta de novo
        sys.exit(f"fonte com problema: {e}")


if __name__ == "__main__":
    main()
