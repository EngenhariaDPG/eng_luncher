//! Erros do núcleo, com mensagens em português prontas para mostrar ao usuário.

use thiserror::Error;

/// Tudo o que pode dar errado no launcher. A mensagem (`Display`) é a que aparece na tela.
#[derive(Debug, Error)]
pub enum Erro {
    /// Falha de rede ao baixar o catálogo ou um instalador.
    #[error("não foi possível baixar {oque}: {detalhe}")]
    Rede { oque: String, detalhe: String },

    /// O arquivo baixado não bate com o SHA-256 do catálogo (corrompido ou trocado): nunca é executado.
    #[error("o arquivo baixado de {programa} está diferente do publicado (SHA-256 não confere); nada foi instalado")]
    ShaNaoConfere { programa: String },

    /// O `catalogo.json` não pôde ser lido ou tem dados inválidos.
    #[error("catálogo inválido: {0}")]
    Catalogo(String),

    /// Programa pedido não existe no catálogo.
    #[error("o programa \"{0}\" não está no catálogo")]
    ProgramaDesconhecido(String),

    /// Ação que não faz sentido na situação atual (ex.: abrir um programa que não está instalado).
    #[error("{0}")]
    AcaoInvalida(String),

    /// Erro de arquivo/pasta (disco cheio, sem permissão...).
    #[error("erro de arquivo: {0}")]
    Arquivo(#[from] std::io::Error),

    /// Erro ao abrir um `.zip`.
    #[error("o pacote .zip está com problema: {0}")]
    Zip(String),

    /// Erro ao ler ou gravar o registro do Windows.
    #[error("erro no registro do Windows: {0}")]
    Registro(String),
}

/// Atalho para `Result<T, Erro>`.
pub type Resultado<T> = Result<T, Erro>;

impl From<zip::result::ZipError> for Erro {
    fn from(e: zip::result::ZipError) -> Self {
        Erro::Zip(e.to_string())
    }
}
