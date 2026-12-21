// Formatação de números e datas para a tela (sem regra de negócio).

/** Bytes em texto curto: 18205382 → "17,4 MB". */
export function tamanho(bytes: number | null | undefined): string {
  if (bytes == null || !Number.isFinite(bytes) || bytes < 0) return '';
  const unidades = ['B', 'KB', 'MB', 'GB'];
  let valor = bytes;
  let i = 0;
  while (valor >= 1024 && i < unidades.length - 1) {
    valor /= 1024;
    i++;
  }
  const casas = i === 0 ? 0 : 1;
  return `${valor.toFixed(casas).replace('.', ',')} ${unidades[i]}`;
}

/** Porcentagem inteira de um download; `null` se o total é desconhecido. */
export function porcentagem(baixados: number, total: number | null): number | null {
  if (!total || total <= 0) return null;
  return Math.min(100, Math.floor((baixados / total) * 100));
}

/** Data `AAAA-MM-DD` → `DD/MM/AAAA` (texto diferente volta como veio). */
export function data(iso: string): string {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso);
  return m ? `${m[3]}/${m[2]}/${m[1]}` : iso;
}

/** Iniciais para o ícone de quem ainda não tem um: "Eng Marketing" → "EM". */
export function iniciais(nome: string): string {
  return nome
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((p) => p[0]!.toUpperCase())
    .join('');
}
