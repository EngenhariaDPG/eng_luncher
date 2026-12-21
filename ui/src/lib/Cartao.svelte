<!--
  Cartão de um programa: ícone, nome, descrição, situação e os botões da situação.
  Não chama o núcleo: avisa o App pelos callbacks (instalar, abrir, desinstalar, novidades).
-->
<script lang="ts">
  import type { Programa, Progresso } from './api';
  import { iniciais, porcentagem, tamanho } from './formato';

  interface Props {
    programa: Programa;
    /** Progresso da instalação deste programa (ausente = parado). */
    progresso?: Progresso | null;
    /** Algum programa está instalando/desinstalando: os botões ficam travados. */
    ocupado: boolean;
    aoInstalar: (id: string) => void;
    aoAbrir: (id: string) => void;
    aoDesinstalar: (p: Programa) => void;
    aoNovidades: (url: string) => void;
  }
  let { programa, progresso = null, ocupado, aoInstalar, aoAbrir, aoDesinstalar, aoNovidades }: Props = $props();

  const s = $derived(programa.situacao);
  const instalado = $derived(s.tipo === 'em_dia' || s.tipo === 'desatualizado');
  /** O ícone é um arquivo de `public/icones`; se falhar, mostra as iniciais. */
  let iconeFalhou = $state(false);

  /** Texto da barra de progresso. */
  const textoProgresso = $derived.by(() => {
    if (!progresso) return '';
    if (progresso.etapa === 'instalando') return 'Instalando… siga as telas do instalador';
    const pct = porcentagem(progresso.baixados, progresso.total);
    const feito = tamanho(progresso.baixados);
    return pct == null ? `Baixando… ${feito}` : `Baixando… ${pct}% (${feito} de ${tamanho(progresso.total)})`;
  });
  const largura = $derived(
    progresso?.etapa === 'baixando' ? (porcentagem(progresso.baixados, progresso.total) ?? 100) : 100,
  );
</script>

<article class={['cartao', { 'em-breve': s.tipo === 'em_breve' }]}>
  <div class="topo">
    <div class="icone">
      {#if programa.icone && !iconeFalhou}
        <img src={programa.icone} alt="" onerror={() => (iconeFalhou = true)} />
      {:else}
        <span>{iniciais(programa.nome)}</span>
      {/if}
    </div>
    <div class="titulo">
      <h2>{programa.nome}</h2>
      <p>{programa.descricao}</p>
    </div>
  </div>

  <div class="situacao">
    {#if s.tipo === 'em_breve'}
      <span class="etiqueta">Em breve</span>
    {:else if s.tipo === 'em_dia'}
      <span class="etiqueta ok">Instalado · <span class="mono">{s.instalada}</span></span>
    {:else if s.tipo === 'desatualizado'}
      <span class="etiqueta alerta">
        Atualização: <span class="mono">{s.instalada}</span> → <span class="mono">{s.publicada}</span>
      </span>
    {:else if s.tipo === 'falta_dependencia'}
      <span class="etiqueta">Precisa do {s.nome}</span>
    {:else}
      <span class="etiqueta acento">
        Disponível · <span class="mono">{programa.versao}</span>
        {#if programa.tamanho}· {tamanho(programa.tamanho)}{/if}
      </span>
    {/if}
    {#if programa.novidades_url && s.tipo !== 'em_breve'}
      <button class="link" onclick={() => aoNovidades(programa.novidades_url!)}>O que mudou</button>
    {/if}
  </div>

  {#if progresso}
    <div class="progresso" aria-live="polite">
      <div class="trilho"><div class={['barra', { andando: progresso.etapa === 'instalando' }]} style:width="{largura}%"></div></div>
      <span>{textoProgresso}</span>
    </div>
  {:else}
    <div class="acoes">
      {#if s.tipo === 'nao_instalado'}
        <button class="botao principal" disabled={ocupado} onclick={() => aoInstalar(programa.id)}>Instalar</button>
      {:else if s.tipo === 'desatualizado'}
        <button class="botao principal" disabled={ocupado} onclick={() => aoInstalar(programa.id)}>Atualizar</button>
      {/if}
      {#if instalado}
        {#if programa.abre_sozinho}
          <button class={['botao', { principal: s.tipo === 'em_dia' }]} disabled={ocupado} onclick={() => aoAbrir(programa.id)}>
            Abrir
          </button>
        {:else if programa.abre_por}
          <span class="dica">Abre pelo {programa.abre_por}</span>
        {/if}
        <button class="botao discreto perigo" disabled={ocupado} onclick={() => aoDesinstalar(programa)}>
          Desinstalar
        </button>
      {/if}
    </div>
  {/if}
</article>

<style>
  .cartao {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 16px;
    background: var(--superficie);
    border: 1px solid var(--borda);
    border-radius: 6px;
    min-height: 176px;
  }
  .cartao.em-breve {
    opacity: 0.6;
  }
  .topo {
    display: flex;
    gap: 12px;
    align-items: flex-start;
  }
  .icone {
    flex: none;
    width: 48px;
    height: 48px;
    border-radius: 6px;
    background: var(--superficie-2);
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  .icone img {
    width: 48px;
    height: 48px;
  }
  .icone span {
    font-weight: 600;
    color: var(--texto-2);
    font-size: var(--t-cartao);
  }
  h2 {
    margin: 0;
    font-size: var(--t-cartao);
    line-height: 20px;
    font-weight: 600;
  }
  p {
    margin: 2px 0 0;
    color: var(--texto-2);
    font-size: var(--t-legenda);
    line-height: 16px;
  }
  .situacao {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  .link {
    font: inherit;
    font-size: var(--t-legenda);
    background: none;
    border: none;
    padding: 0;
    color: var(--acento);
    cursor: pointer;
  }
  .link:hover {
    text-decoration: underline;
  }
  .acoes {
    margin-top: auto;
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .acoes .discreto {
    margin-left: auto;
  }
  .dica {
    color: var(--texto-3);
    font-size: var(--t-legenda);
  }
  .progresso {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: var(--t-legenda);
    color: var(--texto-2);
  }
  .trilho {
    height: 6px;
    border-radius: 3px;
    background: var(--superficie-2);
    overflow: hidden;
  }
  .barra {
    height: 100%;
    background: var(--acento);
    transition: width 0.2s linear;
  }
  .barra.andando {
    animation: pulso 1.2s ease-in-out infinite;
  }
  @keyframes pulso {
    50% {
      opacity: 0.45;
    }
  }
</style>
