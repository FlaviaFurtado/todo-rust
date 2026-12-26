use clap::{Parser, Subcommand};
use rust_project1::tarefas::{self, Filtro, ListaTarefas};
use std::error::Error;

#[derive(Parser)]
#[command(name = "todo", about = "Gerenciador de tarefas em Rust")]
struct Cli {
    #[command(subcommand)]
    comando: Comando,
}

#[derive(Subcommand)]
enum Comando {
    /// Adiciona uma nova tarefa
    Add { titulo: String },
    /// Lista as tarefas (opcionalmente filtrando por status)
    List {
        /// Mostra apenas tarefas pendentes
        #[arg(long, conflicts_with = "concluidas")]
        pendentes: bool,
        /// Mostra apenas tarefas concluídas
        #[arg(long)]
        concluidas: bool,
    },
    /// Marca uma tarefa como concluída pelo ID
    Done { id: usize },
    /// Remove uma tarefa pelo ID
    Remove { id: usize },
    /// Remove todas as tarefas concluídas
    Clear,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let caminho = tarefas::caminho_padrao();
    let mut lista = ListaTarefas::carregar(&caminho)?;

    match cli.comando {
        Comando::Add { titulo } => {
            let id = lista.adicionar(titulo);
            lista.salvar(&caminho)?;
            println!("Tarefa #{id} adicionada!");
        }
        Comando::List {
            pendentes,
            concluidas,
        } => {
            let filtro = if pendentes {
                Filtro::Pendentes
            } else if concluidas {
                Filtro::Concluidas
            } else {
                Filtro::Todas
            };

            let visiveis = lista.filtrar(filtro);
            if lista.itens().is_empty() {
                println!("Nenhuma tarefa cadastrada.");
            } else if visiveis.is_empty() {
                println!("Nenhuma tarefa encontrada para esse filtro.");
            } else {
                for tarefa in visiveis {
                    let status = if tarefa.concluida { "x" } else { " " };
                    match &tarefa.criada_em {
                        Some(data) => {
                            println!(
                                "[{status}] {}: {} ({})",
                                tarefa.id,
                                tarefa.titulo,
                                tarefas::formatar_data_local(data)
                            )
                        }
                        None => println!("[{status}] {}: {}", tarefa.id, tarefa.titulo),
                    }
                }
            }
        }
        Comando::Done { id } => {
            if lista.concluir(id) {
                lista.salvar(&caminho)?;
                println!("Tarefa #{id} marcada como concluída!");
            } else {
                println!("Tarefa #{id} não encontrada.");
            }
        }
        Comando::Remove { id } => {
            if lista.remover(id) {
                lista.salvar(&caminho)?;
                println!("Tarefa #{id} removida!");
            } else {
                println!("Tarefa #{id} não encontrada.");
            }
        }
        Comando::Clear => {
            let removidas = lista.limpar_concluidas();
            if removidas > 0 {
                lista.salvar(&caminho)?;
                println!("{removidas} tarefa(s) concluída(s) removida(s)!");
            } else {
                println!("Nenhuma tarefa concluída para limpar.");
            }
        }
    }

    Ok(())
}
