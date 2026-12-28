# Formato do `catalogo.json` (formato 1)

Gerado por `ferramentas/publicar.py` a partir de `catalogo/programas.json`. Publicado em
`https://github.com/EngenhariaDPG/eng_luncher/releases/download/instaladores/catalogo.json`.
As regras abaixo são conferidas por `crates/nucleo/src/catalogo.rs` — no launcher e antes de publicar.

```json
{
  "formato": 1,
  "publicado_em": "2026-12-21",
  "programas": [ { ... } ]
}
```

## Campos de cada programa

| Campo | Obrigatório | O que é |
| --- | --- | --- |
| `id` | sempre | Identificador fixo (`eng-erp`). Nunca muda. Único no catálogo. |
| `nome`, `descricao` | sempre | O que aparece no cartão. |
| `tipo` | sempre | `instalador` (setup.exe próprio), `zip` (o launcher extrai) ou `em_breve`. |
| `chave_desinstalacao` | sempre | Nome da chave em `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\`. É a identidade da instalação: dela saem versão (`DisplayVersion`), pasta (`InstallLocation`) e desinstalador (`UninstallString`). |
| `versao` | menos `em_breve` | Versão publicada (`1.26.0`; `1.2` = `1.2.0`). |
| `url` | menos `em_breve` | `https://` do arquivo. |
| `sha256` | menos `em_breve` | 64 caracteres hexadecimais minúsculos. O arquivo só é usado se bater. |
| `tamanho` | não | Bytes (barra de progresso). |
| `executavel` | `zip` | Executável relativo à pasta instalada. Sem ele, o cartão não tem "Abrir". |
| `pasta_zip` | `zip` | Pasta de cima dentro do `.zip`; o conteúdo dela vira a pasta do programa. |
| `preservar` | não | Só `zip`: nomes (não caminhos) dentro da pasta do programa que são dados do usuário. Passam para a versão nova e ficam ao desinstalar. |
| `depende_de` | não | `id` de quem tem de estar instalado antes. Também impede desinstalar o outro com este dentro. |
| `abre_por` | não | `id` do programa que abre este (o Financeiro abre pelo Eng ERP). |
| `icone` | não | Caminho de um ícone das telas (`/icones/<id>.png`). Sem ícone, mostra as iniciais. |
| `novidades_url` | não | Link "O que mudou". |

## Só na fonte (`catalogo/programas.json`)

| Campo | O que é |
| --- | --- |
| `arquivo` | Nome do arquivo na pasta passada a `--arquivos`. Vira `url` = Release + nome, e é copiado para a Release. |
| `fonte` | `{"manifesto": "<url do versoes.json>", "id": "<id lá>"}`. A versão vem desse arquivo, não daqui; o arquivo é baixado de lá e conferido. Usado por `atualizar.py` (o fluxo automático) e por `publicar.py`. Formato do `versoes.json` em `ferramentas/fontes.py`. |
| `url_externa` | Endereço público fora da Release (ex.: o Eng HVAC, 317 MB, no HVAC-SISTEMA). O arquivo local só serve para calcular o SHA-256. Fixe o endereço num commit, não num ramo, para não quebrar quando o ramo mudar. |
| `_qualquer` | Campos começados com `_` são comentários e não vão para o catálogo. |

## Mudanças de formato

Mudou algo que um launcher antigo não entenderia → suba `formato` (aqui e em `FORMATO`, no `catalogo.rs`). Um
launcher antigo recusa o catálogo novo com a mensagem "atualize o launcher" em vez de fazer algo errado.
