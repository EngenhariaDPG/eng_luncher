"""Testes da publicação automática (fontes.py e atualizar.py), sem internet: as fontes são um dicionário.
Rodar: python3 -m unittest discover -s ferramentas
"""

import hashlib
import json
import tempfile
import unittest
from pathlib import Path

import atualizar
import fontes

MANIFESTO = "https://exemplo/versoes.json"


def fonte_falsa(arquivos: dict[str, bytes], versoes: dict[str, str]) -> fontes.Fontes:
    """Uma fonte com os arquivos dados (nome → bytes) e as versões (id → versão)."""
    progs = {
        ident: {"versao": v, "arquivo": f"{ident}.exe", "sha256": hashlib.sha256(arquivos[f"{ident}.exe"]).hexdigest(),
                "tamanho": len(arquivos[f"{ident}.exe"]), "url": f"https://exemplo/{ident}.exe"}
        for ident, v in versoes.items()
    }
    conteudo = {MANIFESTO: json.dumps({"formato": 1, "programas": progs}).encode()}
    conteudo.update({f"https://exemplo/{n}": b for n, b in arquivos.items()})
    return fontes.Fontes(ler=lambda url: conteudo[url])


def programa(ident: str, **extra) -> dict:
    p = {"id": ident, "nome": ident.upper(), "descricao": "x", "tipo": "instalador", "versao": "1.0.0",
         "arquivo": f"{ident}.exe", "chave_desinstalacao": ident}
    p.update(extra)
    return p


class TestFontes(unittest.TestCase):
    def test_item_conferido(self):
        f = fonte_falsa({"erp.exe": b"novo"}, {"erp": "1.26.1"})
        self.assertEqual(f.item({"manifesto": MANIFESTO, "id": "erp"})["versao"], "1.26.1")
        with self.assertRaises(fontes.FonteInvalida):
            f.item({"manifesto": MANIFESTO, "id": "nao-existe"})

    def test_sha_diferente_nao_grava(self):
        f = fonte_falsa({"erp.exe": b"novo"}, {"erp": "1.26.1"})
        item = dict(f.item({"manifesto": MANIFESTO, "id": "erp"}), sha256="0" * 64)
        with tempfile.TemporaryDirectory() as d:
            destino = Path(d) / "erp.exe"
            with self.assertRaises(fontes.FonteInvalida):
                f.baixar(item, destino)
            self.assertFalse(destino.exists())


class TestAtualizar(unittest.TestCase):
    def setUp(self):
        self.pasta = tempfile.TemporaryDirectory()
        self.atual = Path(self.pasta.name) / "atual"
        self.saida = Path(self.pasta.name) / "saida"
        self.atual.mkdir()
        # a Release de agora: o ERP 1.26.0, o LaTeX (sem fonte) e o EngLauncher.zip (fora do catálogo)
        (self.atual / "erp.exe").write_bytes(b"velho")
        (self.atual / "latex.zip").write_bytes(b"latex")
        (self.atual / "EngLauncher.zip").write_bytes(b"launcher")
        self.fonte = {"programas": [
            programa("erp", fonte={"manifesto": MANIFESTO, "id": "erp"}),
            programa("latex", tipo="zip", arquivo="latex.zip", pasta_zip="L", executavel="L.exe", versao="1.2"),
            programa("hvac", url_externa="https://fora/hvac.exe", versao="0.11.1", arquivo="hvac.exe"),
        ]}
        publicado = {"formato": 1, "programas": [
            {"id": "erp", "versao": "1.26.0", "sha256": hashlib.sha256(b"velho").hexdigest()},
            {"id": "hvac", "versao": "0.11.1", "sha256": "a" * 64, "tamanho": 317},
        ]}
        (self.atual / "catalogo.json").write_text(json.dumps(publicado))
        self.fonte_arquivo = Path(self.pasta.name) / "programas.json"
        self.fonte_arquivo.write_text(json.dumps(self.fonte))
        atualizar.FONTE = self.fonte_arquivo

    def tearDown(self):
        self.pasta.cleanup()

    def test_novidade_e_release_nova(self):
        f = fonte_falsa({"erp.exe": b"novo"}, {"erp": "1.26.1"})
        publicado = json.loads((self.atual / "catalogo.json").read_text())
        self.assertEqual(atualizar.novidades(self.fonte, publicado, f), ["erp 1.26.0 → 1.26.1"])
        catalogo = atualizar.montar(self.atual, self.saida, f)
        progs = {p["id"]: p for p in catalogo["programas"]}
        self.assertEqual(progs["erp"]["versao"], "1.26.1")
        self.assertEqual((self.saida / "erp.exe").read_bytes(), b"novo")
        # o HVAC não é baixado: o SHA-256 publicado vale; o EngLauncher.zip e o LaTeX vão junto
        self.assertEqual((progs["hvac"]["sha256"], progs["hvac"]["url"]), ("a" * 64, "https://fora/hvac.exe"))
        self.assertTrue((self.saida / "EngLauncher.zip").is_file() and (self.saida / "latex.zip").is_file())
        self.assertFalse((self.saida / "hvac.exe").exists())
        self.assertTrue((self.saida / ".github" / "workflows" / "release.yml").is_file())

    def test_sem_novidade(self):
        f = fonte_falsa({"erp.exe": b"velho"}, {"erp": "1.26.0"})
        publicado = json.loads((self.atual / "catalogo.json").read_text())
        self.assertEqual(atualizar.novidades(self.fonte, publicado, f), [])

    def test_externo_com_versao_nova_a_mao_para(self):
        self.fonte["programas"][2]["versao"] = "0.12.0"
        self.fonte_arquivo.write_text(json.dumps(self.fonte))
        with self.assertRaises(SystemExit):
            atualizar.montar(self.atual, self.saida, fonte_falsa({"erp.exe": b"novo"}, {"erp": "1.26.1"}))


if __name__ == "__main__":
    unittest.main()
