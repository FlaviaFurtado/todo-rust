use chrono::{DateTime, Local, SecondsFormat};
use serde::{Deserialize, Serialize};
use std::env;
use std::error::Error;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatoData {
    DiaMesAno24h,
    MesDiaAno12h,
    AnoMesDia24h,
}

pub fn formato_para_locale(locale: &str) -> FormatoData {
    let limpo = locale
        .split(['.', '@'])
        .next()
        .unwrap_or("")
        .trim()
        .replace('_', "-")
        .to_ascii_lowercase();
    let mut partes = limpo.split('-');
    let idioma = partes.next().unwrap_or("");
    let regiao = partes.next().unwrap_or("");

    if idioma == "en" && matches!(regiao, "us" | "ph" | "bz" | "fm" | "mh" | "mp" | "pw") {
        return FormatoData::MesDiaAno12h;
    }
    if matches!(
        idioma,
        "ja" | "zh" | "ko" | "hu" | "lt" | "eu" | "mn" | "sv"
    ) || matches!(
        regiao,
        "ca" | "cn" | "jp" | "kr" | "tw" | "hk" | "se" | "hu" | "lt"
    ) {
        return FormatoData::AnoMesDia24h;
    }
    FormatoData::DiaMesAno24h
}

pub fn formato_data_sistema() -> FormatoData {
    static FORMATO: OnceLock<FormatoData> = OnceLock::new();
    *FORMATO.get_or_init(|| {
        let locale = env::var("LC_TIME")
            .ok()
            .filter(|v| !v.is_empty() && v != "C" && v != "POSIX")
            .or_else(sys_locale::get_locale)
            .unwrap_or_default();
        formato_para_locale(&locale)
    })
}

pub fn formatar_data_com(valor: &str, formato: FormatoData) -> String {
    match DateTime::parse_from_rfc3339(valor) {
        Ok(dt) => {
            let local = dt.with_timezone(&Local);
            let padrao = match formato {
                FormatoData::DiaMesAno24h => "%d/%m/%Y %H:%M",
                FormatoData::MesDiaAno12h => "%m/%d/%Y %I:%M %p",
                FormatoData::AnoMesDia24h => "%Y-%m-%d %H:%M",
            };
            local.format(padrao).to_string()
        }
        Err(_) => valor.to_string(),
    }
}

pub fn formatar_data_local(valor: &str) -> String {
    formatar_data_com(valor, formato_data_sistema())
}

pub fn caminho_backup(caminho: &Path) -> PathBuf {
    let mut os = caminho.as_os_str().to_os_string();
    os.push(".bak");
    PathBuf::from(os)
}

fn caminho_temporario(caminho: &Path) -> PathBuf {
    let mut os = caminho.as_os_str().to_os_string();
    os.push(format!(".tmp.{}", std::process::id()));
    PathBuf::from(os)
}

fn escrever_atomico(destino: &Path, dados: &[u8]) -> Result<(), Box<dyn Error>> {
    if let Some(pasta) = destino.parent().filter(|p| !p.as_os_str().is_empty())
        && !pasta.exists()
    {
        fs::create_dir_all(pasta)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(pasta, fs::Permissions::from_mode(0o700))?;
        }
    }

    let temporario = caminho_temporario(destino);
    let resultado = (|| -> Result<(), Box<dyn Error>> {
        let mut opcoes = fs::OpenOptions::new();
        opcoes.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opcoes.mode(0o600);
        }

        let mut arquivo = opcoes.open(&temporario)?;
        arquivo.write_all(dados)?;
        arquivo.sync_all()?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&temporario, fs::Permissions::from_mode(0o600))?;
        }

        fs::rename(&temporario, destino)?;
        Ok(())
    })();

    if resultado.is_err() {
        let _ = fs::remove_file(&temporario);
    }

    resultado
}

pub fn caminho_padrao() -> PathBuf {
    #[cfg(windows)]
    if let Some(appdata) = env::var_os("APPDATA").filter(|v| !v.is_empty()) {
        return PathBuf::from(appdata).join("todo").join("tarefas.json");
    }

    if let Some(xdg) = env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(xdg).join("todo").join("tarefas.json");
    }
    if let Some(home) = env::var_os("HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("todo")
            .join("tarefas.json");
    }
    PathBuf::from("tarefas.json")
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Tarefa {
    pub id: usize,
    pub titulo: String,
    pub concluida: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criada_em: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filtro {
    Todas,
    Pendentes,
    Concluidas,
}

#[derive(Debug, Default)]
pub struct ListaTarefas {
    itens: Vec<Tarefa>,
}

impl ListaTarefas {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn carregar(caminho: &Path) -> Result<Self, Box<dyn Error>> {
        let backup = caminho_backup(caminho);

        match fs::read_to_string(caminho) {
            Ok(conteudo) => match serde_json::from_str::<Vec<Tarefa>>(&conteudo) {
                Ok(itens) => Ok(Self { itens }),
                Err(erro_principal) => {
                    if let Ok(conteudo_bak) = fs::read_to_string(&backup)
                        && let Ok(itens) = serde_json::from_str::<Vec<Tarefa>>(&conteudo_bak)
                    {
                        return Ok(Self { itens });
                    }
                    Err(erro_principal.into())
                }
            },
            Err(erro) if erro.kind() == ErrorKind::NotFound => {
                if let Ok(conteudo_bak) = fs::read_to_string(&backup)
                    && let Ok(itens) = serde_json::from_str::<Vec<Tarefa>>(&conteudo_bak)
                {
                    return Ok(Self { itens });
                }
                Ok(Self::new())
            }
            Err(erro) => Err(erro.into()),
        }
    }

    pub fn salvar(&self, caminho: &Path) -> Result<(), Box<dyn Error>> {
        let json = serde_json::to_string_pretty(&self.itens)?;

        if let Ok(anterior) = fs::read(caminho)
            && serde_json::from_slice::<Vec<Tarefa>>(&anterior).is_ok()
        {
            escrever_atomico(&caminho_backup(caminho), &anterior)?;
        }

        escrever_atomico(caminho, json.as_bytes())
    }

    pub fn itens(&self) -> &[Tarefa] {
        &self.itens
    }

    pub fn filtrar(&self, filtro: Filtro) -> Vec<&Tarefa> {
        self.itens
            .iter()
            .filter(|t| match filtro {
                Filtro::Todas => true,
                Filtro::Pendentes => !t.concluida,
                Filtro::Concluidas => t.concluida,
            })
            .collect()
    }

    pub fn adicionar(&mut self, titulo: String) -> usize {
        let proximo_id = self.itens.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        self.itens.push(Tarefa {
            id: proximo_id,
            titulo,
            concluida: false,
            criada_em: Some(Local::now().to_rfc3339_opts(SecondsFormat::Secs, false)),
        });
        proximo_id
    }

    pub fn concluir(&mut self, id: usize) -> bool {
        if let Some(tarefa) = self.itens.iter_mut().find(|t| t.id == id) {
            tarefa.concluida = true;
            true
        } else {
            false
        }
    }

    pub fn alternar(&mut self, id: usize) -> bool {
        if let Some(tarefa) = self.itens.iter_mut().find(|t| t.id == id) {
            tarefa.concluida = !tarefa.concluida;
            true
        } else {
            false
        }
    }

    pub fn remover(&mut self, id: usize) -> bool {
        let antes = self.itens.len();
        self.itens.retain(|t| t.id != id);
        self.itens.len() < antes
    }

    pub fn limpar_concluidas(&mut self) -> usize {
        let antes = self.itens.len();
        self.itens.retain(|t| !t.concluida);
        antes - self.itens.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adiciona_tarefas_com_ids_incrementais() {
        let mut lista = ListaTarefas::new();

        let id1 = lista.adicionar("Estudar módulos".into());
        let id2 = lista.adicionar("Escrever testes".into());

        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
        assert_eq!(lista.itens().len(), 2);
        assert!(!lista.itens()[0].concluida);
    }

    #[test]
    fn conclui_tarefa_existente_e_ignora_inexistente() {
        let mut lista = ListaTarefas::new();
        let id = lista.adicionar("Praticar Rust".into());

        assert!(lista.concluir(id));
        assert!(lista.itens()[0].concluida);
        assert!(!lista.concluir(99));
    }

    #[test]
    fn alterna_status_da_tarefa() {
        let mut lista = ListaTarefas::new();
        let id = lista.adicionar("Alternar".into());

        assert!(lista.alternar(id));
        assert!(lista.itens()[0].concluida);
        assert!(lista.alternar(id));
        assert!(!lista.itens()[0].concluida);
        assert!(!lista.alternar(99));
    }

    #[test]
    fn remove_tarefa_e_nao_reutiliza_id_em_uso() {
        let mut lista = ListaTarefas::new();
        let id1 = lista.adicionar("Primeira".into());
        let _id2 = lista.adicionar("Segunda".into());

        assert!(lista.remover(id1));
        assert!(!lista.remover(id1));
        assert_eq!(lista.itens().len(), 1);
        assert_eq!(lista.adicionar("Terceira".into()), 3);
    }

    #[test]
    fn filtra_tarefas_por_status() {
        let mut lista = ListaTarefas::new();
        let id1 = lista.adicionar("Concluída".into());
        lista.adicionar("Pendente".into());
        lista.concluir(id1);

        assert_eq!(lista.filtrar(Filtro::Todas).len(), 2);
        assert_eq!(lista.filtrar(Filtro::Pendentes).len(), 1);
        assert_eq!(lista.filtrar(Filtro::Concluidas).len(), 1);
        assert_eq!(lista.filtrar(Filtro::Pendentes)[0].titulo, "Pendente");
    }

    #[test]
    fn limpa_apenas_tarefas_concluidas() {
        let mut lista = ListaTarefas::new();
        let id1 = lista.adicionar("Feita".into());
        lista.adicionar("Aberta".into());
        lista.concluir(id1);

        let removidas = lista.limpar_concluidas();

        assert_eq!(removidas, 1);
        assert_eq!(lista.itens().len(), 1);
        assert_eq!(lista.itens()[0].titulo, "Aberta");
    }

    #[test]
    fn salva_e_carrega_de_arquivo_json() {
        let pasta = env::temp_dir().join("rust_project1_test_todo");
        let arquivo = pasta.join("tarefas.json");
        let _ = fs::remove_dir_all(&pasta);

        let mut lista = ListaTarefas::new();
        let id = lista.adicionar("Persistir em JSON".into());
        lista.concluir(id);
        lista.salvar(&arquivo).unwrap();

        let carregada = ListaTarefas::carregar(&arquivo).unwrap();
        assert_eq!(carregada.itens().len(), 1);
        assert_eq!(carregada.itens()[0].titulo, "Persistir em JSON");
        assert!(carregada.itens()[0].concluida);

        let _ = fs::remove_dir_all(&pasta);
    }

    #[test]
    fn escrita_atomica_cria_backup_e_permissoes_privadas() {
        let pasta = env::temp_dir().join("rust_project1_test_protecao_perm");
        let arquivo = pasta.join("tarefas.json");
        let backup = caminho_backup(&arquivo);
        let _ = fs::remove_dir_all(&pasta);

        let mut lista = ListaTarefas::new();
        lista.adicionar("Primeira".into());
        lista.salvar(&arquivo).unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo_pasta = fs::metadata(&pasta).unwrap().permissions().mode() & 0o777;
            let modo_arquivo = fs::metadata(&arquivo).unwrap().permissions().mode() & 0o777;
            assert_eq!(modo_pasta, 0o700);
            assert_eq!(modo_arquivo, 0o600);
        }
        assert!(!caminho_temporario(&arquivo).exists());

        lista.adicionar("Segunda".into());
        lista.salvar(&arquivo).unwrap();

        assert!(backup.exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo_backup = fs::metadata(&backup).unwrap().permissions().mode() & 0o777;
            assert_eq!(modo_backup, 0o600);
        }

        let do_backup = ListaTarefas::carregar(&backup).unwrap();
        assert_eq!(do_backup.itens().len(), 1);
        assert_eq!(do_backup.itens()[0].titulo, "Primeira");

        let atual = ListaTarefas::carregar(&arquivo).unwrap();
        assert_eq!(atual.itens().len(), 2);

        let _ = fs::remove_dir_all(&pasta);
    }

    #[test]
    fn recupera_automaticamente_do_backup_se_json_corromper() {
        let pasta = env::temp_dir().join("rust_project1_test_protecao_recupera");
        let arquivo = pasta.join("tarefas.json");
        let _ = fs::remove_dir_all(&pasta);

        let mut lista = ListaTarefas::new();
        lista.adicionar("Versão 1".into());
        lista.salvar(&arquivo).unwrap();

        lista.adicionar("Versão 2".into());
        lista.salvar(&arquivo).unwrap();

        fs::write(&arquivo, "{json corrompido").unwrap();

        let recuperada = ListaTarefas::carregar(&arquivo).unwrap();
        assert_eq!(recuperada.itens().len(), 1);
        assert_eq!(recuperada.itens()[0].titulo, "Versão 1");

        let _ = fs::remove_dir_all(&pasta);
    }

    #[test]
    fn retorna_erro_se_principal_corrompido_e_sem_backup() {
        let pasta = env::temp_dir().join("rust_project1_test_protecao_erro");
        let arquivo = pasta.join("tarefas.json");
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).unwrap();

        fs::write(&arquivo, "{json corrompido").unwrap();

        assert!(ListaTarefas::carregar(&arquivo).is_err());

        let _ = fs::remove_dir_all(&pasta);
    }

    #[test]
    fn nova_tarefa_registra_data_de_criacao() {
        let mut lista = ListaTarefas::new();
        lista.adicionar("Com data".into());

        let data = lista.itens()[0]
            .criada_em
            .as_deref()
            .expect("deve registrar data de criação");
        assert!(DateTime::parse_from_rfc3339(data).is_ok());
    }

    #[test]
    fn formata_data_conforme_regiao() {
        assert_eq!(
            formato_para_locale("pt_BR.UTF-8"),
            FormatoData::DiaMesAno24h
        );
        assert_eq!(formato_para_locale("en-US"), FormatoData::MesDiaAno12h);
        assert_eq!(formato_para_locale("ja-JP"), FormatoData::AnoMesDia24h);

        let eua = formatar_data_com("2026-12-26T12:45:00-03:00", FormatoData::MesDiaAno12h);
        assert!(eua.contains('/'));
        assert!(eua.contains("AM") || eua.contains("PM"));

        let iso = formatar_data_com("2026-12-26T12:45:00-03:00", FormatoData::AnoMesDia24h);
        assert!(iso.contains('-'));
        assert!(iso.contains(':'));

        assert_eq!(
            formatar_data_com("26/12/2026 12:45", FormatoData::DiaMesAno24h),
            "26/12/2026 12:45"
        );
    }

    #[test]
    fn carrega_json_antigo_sem_campo_criada_em() {
        let pasta = env::temp_dir().join("rust_project1_test_json_antigo");
        let arquivo = pasta.join("tarefas.json");
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).unwrap();

        fs::write(
            &arquivo,
            r#"[{"id":1,"titulo":"Antiga","concluida":false}]"#,
        )
        .unwrap();

        let carregada = ListaTarefas::carregar(&arquivo).unwrap();
        assert_eq!(carregada.itens().len(), 1);
        assert_eq!(carregada.itens()[0].titulo, "Antiga");
        assert!(carregada.itens()[0].criada_em.is_none());

        let _ = fs::remove_dir_all(&pasta);
    }
}
