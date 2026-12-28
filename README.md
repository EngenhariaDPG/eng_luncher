# Eng Launcher

<img src="ui/public/icones/launcher.svg" width="64" align="right" alt="">

Um lugar só para **instalar, atualizar, abrir e desinstalar** os programas da suíte Eng no Windows.

**[⬇ Baixar o Eng Launcher (EngLauncher.zip)](https://github.com/EngenhariaDPG/eng_luncher/releases/download/instaladores/EngLauncher.zip)**
— extraia a pasta e abra o `EngLauncher.exe`.

![Eng Launcher](docs/imagens/launcher.png)

## Programas

| Programa | Como chega | Observação |
| --- | --- | --- |
| Eng CRM | instalador | |
| Eng ERP | instalador | |
| Eng ERP Financeiro | instalador | precisa do Eng ERP; abre pelo Eng ERP |
| Eng HVAC | instalador | baixado do repositório HVAC-SISTEMA (317 MB) |
| Eng LaTeX | `.zip` | |
| JF Obras | `.zip` | os dados (`JF Obras - dados`) são preservados ao atualizar e desinstalar |
| Eng Vault, Eng Custos, Eng BIM, Eng Marketing | — | aparecem como "em breve" até terem versão |

## Como funciona

```
 repositórios de cada programa                 eng_luncher (público)                     seu computador
 ─────────────────────────────                 ─────────────────────                     ──────────────
 ENG-CLAUDE (privado), HVAC-SISTEMA,  ──▶  ramo `instaladores` ──Actions──▶ Release  ──▶  Eng Launcher
 ENG-LATEX...  (geram o .exe/.zip)          (ferramentas/publicar.py)        "instaladores"  lê catalogo.json
```

1. **Catálogo**: `catalogo.json`, na Release `instaladores`. Diz, de cada programa, a versão, de onde baixar, o
   SHA-256 e como ele se registra no Windows. Formato: [`docs/catalogo.md`](docs/catalogo.md).
2. **Sem senha**: o código do CRM/ERP continua privado no ENG-CLAUDE; para cá vem só o instalador pronto. A Release
   é recriada por um fluxo do GitHub Actions que usa a permissão do próprio repositório — nenhum token pessoal.
3. **No computador**: o launcher compara a versão publicada com a instalada (chaves de desinstalação do Windows em
   `HKCU`) e mostra **Instalar**, **Atualizar** ou **Abrir**. Cada download é conferido pelo SHA-256 antes de ser
   usado. Nada pede administrador.
4. **Sem internet**: usa a última lista guardada e abre o que já está instalado.

## Publicar uma versão nova de um programa

**Programas com `fonte` (Eng CRM, Eng ERP, Financeiro, JF Obras): nada a fazer aqui.** O repositório do programa
publica o `versoes.json` dele (o ENG-CLAUDE grava o seu a cada `scripts/publicar-instaladores.sh`). O fluxo
**Atualizar o catálogo** (`.github/workflows/atualizar-catalogo.yml`, a cada 30 minutos, ou o botão "Run workflow" na
aba Actions) lê esse arquivo, baixa o que mudou, confere o SHA-256 e as regras do launcher e recria a Release. O
launcher instalado mostra "Atualizar" na próxima vez que abrir: **não precisa instalar launcher novo**.

**Os outros (Eng HVAC, Eng LaTeX) e a primeira publicação:**

1. Atualize a `versao` (e o `arquivo`, se o nome mudou) em [`catalogo/programas.json`](catalogo/programas.json).
2. Ponha todos os arquivos numa pasta e rode:
   ```bash
   python3 ferramentas/publicar.py --arquivos /pasta/dos/instaladores --extra EngLauncher.zip --enviar
   ```
   O script calcula SHA-256 e tamanho, confere o catálogo com as mesmas regras do launcher e envia o ramo
   `instaladores`. Em 1–2 minutos a Release está no ar e os launchers mostram "Atualizar".

## Estrutura

```
crates/nucleo/      regras: catálogo, versões, registro do Windows, download conferido, zip, ações (com testes)
apps/desktop/       o EngLauncher.exe (Tauri): só liga as telas ao núcleo
ui/                 telas (Svelte), no visual grafite da suíte
catalogo/           programas.json — a fonte do catálogo
ferramentas/        build-windows.sh (gera o .exe e o zip), publicar.py (publica)
publicacao/         o fluxo que recria a Release e o LEIA-ME do pacote
docs/               formato do catálogo e imagens
```

## Compilar

```bash
cd ui && pnpm install && pnpm build && cd ..
cargo test -p eng-launcher-nucleo          # testes das regras (rodam no Linux)
ferramentas/build-windows.sh               # EngLauncher.exe + zip, a partir do Linux (mingw)
```

Para revisar as telas no navegador: `cd ui && pnpm dev` (fora do Tauri elas mostram dados de exemplo).
