# Changelog — Eng Launcher

## Não lançado

- Ícone próprio do Eng LaTeX (`ui/public/icones/eng-latex.png`, 128 px), o mesmo do `EngLaTeX.exe` 1.2.1, no lugar
  do provisório de 64 px.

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
