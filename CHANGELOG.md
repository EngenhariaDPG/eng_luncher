# Changelog — Eng Launcher

## Publicação automática — 2026-12-28

O launcher instalado (0.1.0) não muda: o que muda é como o catálogo é publicado.

- O fluxo **Atualizar o catálogo** (a cada 30 minutos) lê o `versoes.json` do ENG-CLAUDE e publica sozinho a versão
  nova do Eng CRM, do Eng ERP, do Financeiro e do JF Obras. Antes, cada versão pedia publicar à mão aqui, e o
  launcher não mostrava "Atualizar" (o Eng ERP 1.26.1 ficou de fora assim).
- `ferramentas/fontes.py` (o versoes.json), `ferramentas/atualizar.py` (o fluxo) e o campo `fonte` em
  `catalogo/programas.json`; o `publicar.py` usa a mesma fonte.

## 0.1.0 — 2026-12-21

Primeira versão.

- Lista os programas da suíte a partir do catálogo publicado nas Releases do `eng_luncher` (sem senha).
- **Instalar**, **Atualizar**, **Abrir** e **Desinstalar** cada programa.
- Todo arquivo baixado é conferido pelo SHA-256 do catálogo antes de ser usado.
- Programas com instalador próprio (Eng CRM, Eng ERP, Financeiro, Eng HVAC): o launcher roda o instalador e confere
  a versão no registro do Windows.
- Programas em `.zip` (Eng LaTeX, JF Obras): o launcher extrai, registra em "Aplicativos instalados" e preserva os
  dados do usuário que ficam dentro da pasta (`JF Obras - dados`).
- O Financeiro só instala com o Eng ERP instalado, e o Eng ERP não desinstala com o Financeiro dentro.
- Sem internet: mostra a última lista guardada e abre o que já está instalado.
