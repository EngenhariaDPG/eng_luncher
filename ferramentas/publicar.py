#!/usr/bin/env python3
"""Publica os instaladores e o catálogo nas Releases públicas do eng_luncher.

Como funciona (sem senha nem token):
  1. Lê catalogo/programas.json (a fonte, editada à mão) e procura cada "arquivo" na pasta indicada.
  2. Calcula SHA-256 e tamanho de cada arquivo e gera o catalogo.json (formato em docs/catalogo.md).
  3. Monta o ramo `instaladores` com UM commit só: os arquivos a publicar + catalogo.json + o fluxo do GitHub
     Actions (publicacao/release.yml). Com --enviar, envia com --force.
  4. No GitHub, o fluxo roda com a permissão do próprio repositório e recria a Release "instaladores" com esses
     arquivos. O launcher baixa de lá.

Arquivos com "url_externa" (ex.: o Eng HVAC, 317 MB, já público no HVAC-SISTEMA) não são copiados: só têm o
SHA-256 calculado a partir da cópia local, e o catálogo aponta para o endereço externo.

Programas com "fonte" (o ENG-CLAUDE) pegam a versão do versoes.json do repositório deles, e o arquivo que falta na
pasta é baixado de lá e conferido (fontes.py). A publicação automática (atualizar.py, a cada 30 minutos) faz o mesmo
sozinha: este script fica para a primeira publicação e para os programas sem fonte.

Uso:
  python3 ferramentas/publicar.py --arquivos /pasta/com/os/instaladores [--extra EngLauncher.zip] [--enviar]
"""

import argparse
import datetime
import json
import shutil
import subprocess
import sys
from pathlib import Path

import fontes
from fontes import sha256

RAIZ = Path(__file__).resolve().parent.parent
FONTE = RAIZ / "catalogo" / "programas.json"
FLUXO = RAIZ / "publicacao" / "release.yml"
SAIDA = RAIZ / "publicar"
REPOSITORIO = "https://github.com/EngenhariaDPG/eng_luncher"
# a Release se chama "instaladores" e é refeita a cada publicação: os endereços não mudam
URL_BASE = f"{REPOSITORIO}/releases/download/instaladores/"
FORMATO = 1

# campos de programas.json que não vão para o catálogo (são só da publicação)
SO_DA_FONTE = {"arquivo", "url_externa", "fonte"}


def montar_catalogo(fonte: dict, pasta: Path) -> tuple[dict, list[Path]]:
    """Gera o catálogo e a lista de arquivos a copiar para a Release."""
    programas, copiar = [], []
    for p in fonte["programas"]:
        # chaves começadas com "_" são comentários
        saida = {k: v for k, v in p.items() if not k.startswith("_") and k not in SO_DA_FONTE}
        if p["tipo"] != "em_breve" and "_sha256" in p:
            # o externo que não mudou de versão (atualizar.py): o SHA-256 e o tamanho do catálogo publicado
            saida.update(sha256=p["_sha256"], tamanho=p["_tamanho"], url=p["url_externa"])
        elif p["tipo"] != "em_breve":
            arquivo = pasta / p["arquivo"]
            if not arquivo.is_file():
                sys.exit(f"falta o arquivo de {p['id']}: {arquivo}")
            saida["sha256"] = sha256(arquivo)
            saida["tamanho"] = arquivo.stat().st_size
            if "url_externa" in p:
                saida["url"] = p["url_externa"]
            else:
                saida["url"] = URL_BASE + arquivo.name
                copiar.append(arquivo)
        programas.append(saida)
    catalogo = {
        "formato": FORMATO,
        "publicado_em": datetime.date.today().isoformat(),
        "programas": programas,
    }
    return catalogo, copiar


def versoes_md(catalogo: dict) -> str:
    """Notas da Release: tabela com programa, versão e início do SHA-256."""
    linhas = ["# Instaladores mais recentes", "", "| Programa | Versão | SHA-256 |", "| --- | --- | --- |"]
    for p in catalogo["programas"]:
        if p["tipo"] == "em_breve":
            continue
        linhas.append(f"| {p['nome']} | {p['versao']} | `{p['sha256'][:16]}…` |")
    linhas += ["", f"Publicado em {catalogo['publicado_em']}. Baixe o EngLauncher.zip para instalar e atualizar tudo."]
    return "\n".join(linhas) + "\n"


def git(*args: str, cwd: Path) -> None:
    subprocess.run(["git", *args], cwd=cwd, check=True)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--arquivos", required=True, type=Path, help="pasta com os instaladores e zips")
    ap.add_argument("--extra", nargs="*", default=[], help="arquivos publicados fora do catálogo (o EngLauncher.zip)")
    ap.add_argument("--enviar", action="store_true", help="envia o ramo instaladores ao GitHub (--force)")
    a = ap.parse_args()

    fonte = json.loads(FONTE.read_text(encoding="utf-8"))
    # os programas com fonte: a versão do versoes.json; o arquivo que falta (ou é outro) vem de lá, conferido
    lidas = fontes.Fontes()
    for p in fonte["programas"]:
        item = fontes.aplicar(p, lidas)
        destino = a.arquivos / p.get("arquivo", "")
        if item and (not destino.is_file() or sha256(destino) != item["sha256"]):
            print(f"baixando {p['id']} {item['versao']} da fonte")
            lidas.baixar(item, destino)
    catalogo, copiar = montar_catalogo(fonte, a.arquivos)
    copiar += [a.arquivos / e for e in a.extra]

    # a pasta de saída é refeita do zero
    if SAIDA.exists():
        shutil.rmtree(SAIDA)
    (SAIDA / ".github" / "workflows").mkdir(parents=True)
    for arquivo in copiar:
        shutil.copy2(arquivo, SAIDA / arquivo.name)
    (SAIDA / "catalogo.json").write_text(json.dumps(catalogo, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    (SAIDA / "VERSOES.md").write_text(versoes_md(catalogo), encoding="utf-8")
    shutil.copy2(FLUXO, SAIDA / ".github" / "workflows" / "release.yml")

    # confere o catálogo gerado com as mesmas regras do launcher (o núcleo em Rust)
    subprocess.run(
        ["cargo", "run", "-q", "-p", "eng-launcher-nucleo", "--example", "conferir_catalogo", "--", str(SAIDA / "catalogo.json")],
        cwd=RAIZ,
        check=True,
    )

    git("init", "-q", "-b", "instaladores", cwd=SAIDA)
    git("add", "-A", cwd=SAIDA)
    resumo = ", ".join(f"{p['nome']} {p['versao']}" for p in catalogo["programas"] if p["tipo"] != "em_breve")
    git("-c", "user.name=Claude", "-c", "user.email=noreply@anthropic.com", "commit", "-qm", f"Instaladores: {resumo}", cwd=SAIDA)
    print(f"ramo pronto em {SAIDA}: {resumo}")
    if a.enviar:
        # refs/heads explícito: a Release cria uma tag com o mesmo nome do ramo
        git("-c", "protocol.version=1", "push", "-q", "--force", REPOSITORIO, "instaladores:refs/heads/instaladores", cwd=SAIDA)
        print("enviado: a Release \"instaladores\" é refeita pelo GitHub Actions em 1 ou 2 minutos")


if __name__ == "__main__":
    main()
