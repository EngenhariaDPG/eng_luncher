// Ponte entre as telas e o núcleo em Rust (comandos do `apps/desktop/src/main.rs`).
// Os tipos espelham as structs do núcleo (`estado.rs` e `acoes.rs`): mudou lá, muda aqui.

import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

/** Situação de um programa neste computador (`estado::Situacao`). */
export type Situacao =
  | { tipo: 'em_breve' }
  | { tipo: 'falta_dependencia'; nome: string }
  | { tipo: 'nao_instalado' }
  | { tipo: 'em_dia'; instalada: string }
  | { tipo: 'desatualizado'; instalada: string; publicada: string };

/** Um programa como a tela recebe (`estado::ProgramaNaTela`). */
export interface Programa {
  id: string;
  nome: string;
  descricao: string;
  icone: string | null;
  versao: string | null;
  tamanho: number | null;
  novidades_url: string | null;
  abre_sozinho: boolean;
  abre_por: string | null;
  situacao: Situacao;
}

/** De onde veio o catálogo (`acoes::Origem`). */
export type Origem = { tipo: 'internet' } | { tipo: 'guardado'; motivo: string };

/** Resposta do comando `listar`. */
export interface Lista {
  programas: Programa[];
  origem: Origem;
  publicado_em: string;
  versao_launcher: string;
  pedido_desinstalar: string | null;
}

/** Passo de uma instalação (`acoes::Progresso`). */
export type Progresso =
  | { etapa: 'baixando'; baixados: number; total: number | null }
  | { etapa: 'instalando' };

export const listar = () => invoke<Lista>('listar');
export const instalar = (id: string) => invoke<Situacao>('instalar', { id });
export const abrir = (id: string) => invoke<void>('abrir', { id });
export const desinstalar = (id: string) => invoke<Situacao>('desinstalar', { id });

/** Escuta o progresso das instalações. Devolve a função que para de escutar. */
export function ouvirProgresso(aoReceber: (id: string, p: Progresso) => void): Promise<UnlistenFn> {
  return listen<{ id: string; progresso: Progresso }>('progresso', (e) => aoReceber(e.payload.id, e.payload.progresso));
}
