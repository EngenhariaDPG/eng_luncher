<!--
  Janela de confirmação da desinstalação. Diz o que sai e o que fica (os dados ficam: é o que os
  desinstaladores da suíte fazem).
-->
<script lang="ts">
  import type { Programa } from './api';

  interface Props {
    programa: Programa;
    aoConfirmar: () => void;
    aoCancelar: () => void;
  }
  let { programa, aoConfirmar, aoCancelar }: Props = $props();

  /** Esc cancela. */
  function tecla(e: KeyboardEvent) {
    if (e.key === 'Escape') aoCancelar();
  }
</script>

<svelte:window onkeydown={tecla} />

<div class="fundo" role="presentation" onclick={aoCancelar}>
  <div class="janela" role="dialog" aria-modal="true" aria-labelledby="titulo-confirmar" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={() => {}}>
    <h2 id="titulo-confirmar">Desinstalar o {programa.nome}?</h2>
    <p>O programa sai deste computador. Seus dados (banco, arquivos e configurações) ficam guardados: ao instalar de novo, tudo volta como estava.</p>
    {#if programa.abre_sozinho}
      <p class="legenda">Feche o {programa.nome} antes de continuar.</p>
    {/if}
    <div class="acoes">
      <button class="botao" onclick={aoCancelar}>Cancelar</button>
      <button class="botao perigo cheio" onclick={aoConfirmar}>Desinstalar</button>
    </div>
  </div>
</div>

<style>
  .fundo {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.55);
    display: grid;
    place-items: center;
    z-index: 10;
  }
  .janela {
    width: min(440px, calc(100vw - 48px));
    background: var(--superficie);
    border: 1px solid var(--borda-forte);
    border-radius: 6px;
    padding: 20px;
  }
  h2 {
    margin: 0 0 8px;
    font-size: var(--t-cartao);
    line-height: 20px;
  }
  p {
    margin: 0 0 8px;
    color: var(--texto-2);
  }
  .legenda {
    font-size: var(--t-legenda);
    color: var(--texto-3);
  }
  .acoes {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 16px;
  }
</style>
