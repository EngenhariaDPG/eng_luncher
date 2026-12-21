<!--
  Tela única do Eng Launcher: a barra de cima (catálogo, verificar atualizações) e um cartão por programa.
  Instala um programa por vez; enquanto isso, os outros botões ficam travados.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import * as api from './lib/api';
  import type { Lista, Programa, Progresso } from './lib/api';
  import { demo, noTauri } from './lib/demo';
  import { data } from './lib/formato';
  import Cartao from './lib/Cartao.svelte';
  import Confirmar from './lib/Confirmar.svelte';

  // Fora do Tauri (navegador, para revisar as telas), usa dados de exemplo
  const ponte = noTauri() ? api : demo;

  let lista = $state<Lista | null>(null);
  let carregando = $state(true);
  let erro = $state<string | null>(null);
  /** Programa em instalação/desinstalação (só um por vez). */
  let emAndamento = $state<string | null>(null);
  let progresso = $state<Record<string, Progresso>>({});
  /** Programa esperando a confirmação de desinstalar. */
  let confirmar = $state<Programa | null>(null);

  const atualizacoes = $derived(lista?.programas.filter((p) => p.situacao.tipo === 'desatualizado').length ?? 0);

  async function carregar() {
    carregando = true;
    erro = null;
    try {
      lista = await ponte.listar();
      // `--desinstalar <id>` (vindo de "Aplicativos instalados" do Windows): já abre a confirmação
      const pedido = lista.pedido_desinstalar && lista.programas.find((p) => p.id === lista!.pedido_desinstalar);
      if (pedido) confirmar = pedido;
    } catch (e) {
      erro = String(e);
    } finally {
      carregando = false;
    }
  }

  /** Troca a situação de um programa na lista depois de uma ação. */
  function trocarSituacao(id: string, situacao: api.Situacao) {
    if (!lista) return;
    lista.programas = lista.programas.map((p) => (p.id === id ? { ...p, situacao } : p));
  }

  /** Roda uma ação longa (instalar/desinstalar) travando os outros botões. */
  async function executar(id: string, acao: () => Promise<api.Situacao>) {
    emAndamento = id;
    erro = null;
    try {
      trocarSituacao(id, await acao());
      // outro programa pode ter mudado (ex.: o Financeiro depois de instalar o ERP): recarrega a lista
      await carregar();
    } catch (e) {
      erro = String(e);
    } finally {
      emAndamento = null;
      delete progresso[id];
    }
  }

  const instalar = (id: string) => executar(id, () => ponte.instalar(id));

  async function desinstalarConfirmado() {
    const p = confirmar;
    confirmar = null;
    if (p) await executar(p.id, () => ponte.desinstalar(p.id));
  }

  async function abrir(id: string) {
    erro = null;
    try {
      await ponte.abrir(id);
    } catch (e) {
      erro = String(e);
    }
  }

  async function novidades(url: string) {
    try {
      await openUrl(url);
    } catch (e) {
      erro = String(e);
    }
  }

  onMount(() => {
    const parar = ponte.ouvirProgresso((id, p) => (progresso[id] = p));
    carregar();
    return () => {
      parar.then((f) => f());
    };
  });
</script>

<div class="tela">
  <header>
    <img src="/icones/launcher.svg" alt="" class="logo" />
    <div class="marca">
      <h1>Eng Launcher</h1>
      {#if lista}
        <span class="legenda">
          Catálogo de {data(lista.publicado_em)} · launcher <span class="mono">{lista.versao_launcher}</span>
        </span>
      {/if}
    </div>
    {#if atualizacoes > 0}
      <span class="etiqueta alerta">{atualizacoes} {atualizacoes === 1 ? 'atualização' : 'atualizações'}</span>
    {/if}
    <button class="botao" disabled={carregando || emAndamento !== null} onclick={carregar}>
      {carregando ? 'Verificando…' : 'Verificar atualizações'}
    </button>
  </header>

  {#if lista?.origem.tipo === 'guardado'}
    <div class="aviso">Sem conexão com o catálogo: mostrando a última lista guardada neste computador. ({lista.origem.motivo})</div>
  {/if}
  {#if erro}
    <div class="aviso perigo" role="alert">
      <span>{erro}</span>
      <button class="botao discreto" onclick={() => (erro = null)}>Fechar</button>
    </div>
  {/if}

  <main>
    {#if lista}
      <div class="grade">
        {#each lista.programas as programa (programa.id)}
          <Cartao
            {programa}
            progresso={progresso[programa.id] ?? (emAndamento === programa.id ? { etapa: 'instalando' } : null)}
            ocupado={emAndamento !== null}
            aoInstalar={instalar}
            aoAbrir={abrir}
            aoDesinstalar={(p) => (confirmar = p)}
            aoNovidades={novidades}
          />
        {/each}
      </div>
    {:else if carregando}
      <p class="vazio">Carregando o catálogo…</p>
    {/if}
  </main>
</div>

{#if confirmar}
  <Confirmar programa={confirmar} aoConfirmar={desinstalarConfirmado} aoCancelar={() => (confirmar = null)} />
{/if}

<style>
  .tela {
    height: 100%;
    display: flex;
    flex-direction: column;
  }
  header {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 20px;
    background: var(--barra);
    border-bottom: 1px solid var(--borda);
  }
  .logo {
    width: 32px;
    height: 32px;
  }
  .marca {
    display: flex;
    flex-direction: column;
    margin-right: auto;
  }
  h1 {
    margin: 0;
    font-size: var(--t-pagina);
    line-height: 28px;
    font-weight: 600;
  }
  .legenda {
    font-size: var(--t-legenda);
    line-height: 16px;
    color: var(--texto-3);
  }
  .aviso {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin: 12px 20px 0;
    padding: 8px 12px;
    border-radius: 4px;
    background: var(--alerta-suave);
    color: var(--alerta);
  }
  .aviso.perigo {
    background: var(--perigo-suave);
    color: var(--perigo);
  }
  main {
    flex: 1;
    overflow: auto;
    padding: 20px;
  }
  .grade {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: 16px;
  }
  .vazio {
    color: var(--texto-3);
  }
</style>
