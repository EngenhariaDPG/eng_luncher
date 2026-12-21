import { describe, expect, it } from 'vitest';
import { data, iniciais, porcentagem, tamanho } from './formato';

describe('formato', () => {
  it('tamanho em MB com vírgula', () => {
    expect(tamanho(18205382)).toBe('17,4 MB');
    expect(tamanho(512)).toBe('512 B');
    expect(tamanho(null)).toBe('');
  });

  it('porcentagem limitada a 100 e nula sem total', () => {
    expect(porcentagem(50, 200)).toBe(25);
    expect(porcentagem(300, 200)).toBe(100);
    expect(porcentagem(10, null)).toBeNull();
  });

  it('data no formato brasileiro', () => {
    expect(data('2026-12-21')).toBe('21/12/2026');
    expect(data('ontem')).toBe('ontem');
  });

  it('iniciais do nome', () => {
    expect(iniciais('Eng Marketing')).toBe('EM');
    expect(iniciais('JF Obras')).toBe('JO');
  });
});
