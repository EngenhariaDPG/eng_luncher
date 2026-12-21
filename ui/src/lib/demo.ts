// Dados de exemplo para abrir as telas no navegador (fora do Tauri), só para revisar o visual e tirar os prints
// do README. Não tem efeito nenhum no computador.

import type { Lista, Progresso, Situacao } from './api';

/** `true` quando as telas estão dentro do Tauri (o programa de verdade). */
export function noTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

const exemplo: Lista = {
  publicado_em: '2026-12-21',
  versao_launcher: '0.1.0',
  origem: { tipo: 'internet' },
  pedido_desinstalar: null,
  programas: [
    { id: 'eng-crm', nome: 'Eng CRM', descricao: 'Prospecção, campanhas, agenda e propostas', icone: '/icones/eng-crm.png',
      versao: '2.57.0', tamanho: 18205382, novidades_url: null, abre_sozinho: true, abre_por: null,
      situacao: { tipo: 'desatualizado', instalada: '2.56.1', publicada: '2.57.0' } },
    { id: 'eng-erp', nome: 'Eng ERP', descricao: 'Clientes, projetos, contratos, OS e vistorias', icone: '/icones/eng-erp.png',
      versao: '1.26.0', tamanho: 13561453, novidades_url: null, abre_sozinho: true, abre_por: null,
      situacao: { tipo: 'em_dia', instalada: '1.26.0' } },
    { id: 'eng-erp-financeiro', nome: 'Eng ERP Financeiro', descricao: 'Contas a pagar e a receber, dentro do Eng ERP',
      icone: '/icones/eng-erp-financeiro.png', versao: '1.6.0', tamanho: 1903505, novidades_url: null,
      abre_sozinho: false, abre_por: 'Eng ERP', situacao: { tipo: 'nao_instalado' } },
    { id: 'eng-hvac', nome: 'Eng HVAC', descricao: 'Projeto de climatização: carga térmica, dutos e memorial',
      icone: '/icones/eng-hvac.png', versao: '0.11.1', tamanho: 317269708, novidades_url: null, abre_sozinho: true,
      abre_por: null, situacao: { tipo: 'nao_instalado' } },
    { id: 'eng-latex', nome: 'Eng LaTeX', descricao: 'Editor e compilador LaTeX offline', icone: '/icones/eng-latex.png',
      versao: '1.2', tamanho: 35756715, novidades_url: null, abre_sozinho: true, abre_por: null,
      situacao: { tipo: 'nao_instalado' } },
    { id: 'jf-obras', nome: 'JF Obras', descricao: 'Obras do CNO: mapa, rotas e visitas', icone: '/icones/jf-obras.png',
      versao: '1.0.0', tamanho: 5204993, novidades_url: null, abre_sozinho: true, abre_por: null,
      situacao: { tipo: 'em_dia', instalada: '1.0.0' } },
    { id: 'eng-vault', nome: 'Eng Vault', descricao: 'Controle de revisões de arquivos de engenharia',
      icone: '/icones/eng-vault.png', versao: null, tamanho: null, novidades_url: null, abre_sozinho: true,
      abre_por: null, situacao: { tipo: 'em_breve' } },
    { id: 'eng-custos', nome: 'Eng Custos', descricao: 'Custo e PCP de projetos de fabricação', icone: null,
      versao: null, tamanho: null, novidades_url: null, abre_sozinho: true, abre_por: null,
      situacao: { tipo: 'em_breve' } },
  ],
};

/** Mesma interface de `api.ts`, com respostas de exemplo. */
export const demo = {
  listar: async (): Promise<Lista> => structuredClone(exemplo),
  instalar: async (_id: string): Promise<Situacao> => {
    throw new Error('modo de exemplo: abra o EngLauncher.exe para instalar de verdade');
  },
  abrir: async (_id: string): Promise<void> => {
    throw new Error('modo de exemplo: abra o EngLauncher.exe para abrir os programas');
  },
  desinstalar: async (_id: string): Promise<Situacao> => {
    throw new Error('modo de exemplo: nada foi desinstalado');
  },
  ouvirProgresso: async (_f: (id: string, p: Progresso) => void) => () => {},
};
