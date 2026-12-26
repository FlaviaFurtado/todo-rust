#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{
    self, Align, Button, Color32, CornerRadius, Frame, Key, Layout, Margin, RichText, ScrollArea,
    Stroke, TextEdit, ViewportBuilder, ViewportCommand, Visuals, WindowLevel,
};
use rust_project1::tarefas::{self, Filtro, ListaTarefas};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

const PRETO: Color32 = Color32::BLACK;
const BRANCO: Color32 = Color32::WHITE;
const CINZA_TEXTO: Color32 = Color32::from_rgb(150, 150, 150);
const CINZA_CONCLUIDA: Color32 = Color32::from_rgb(128, 128, 128);
const CARD_PENDENTE: Color32 = Color32::from_rgb(18, 18, 18);
const BORDA_PENDENTE: Color32 = Color32::from_rgb(42, 42, 42);
const CARD_CONCLUIDO: Color32 = Color32::from_rgb(10, 10, 10);
const BORDA_CONCLUIDA: Color32 = Color32::from_rgb(28, 28, 28);
const BOTAO_INATIVO: Color32 = Color32::from_rgb(20, 20, 20);
const BORDA_BOTAO: Color32 = Color32::from_rgb(58, 58, 58);

enum Acao {
    Alternar(usize),
    Remover(usize),
}

struct TodoApp {
    caminho: PathBuf,
    lista: ListaTarefas,
    novo_titulo: String,
    filtro: Filtro,
    fixada: bool,
    erro: Option<String>,
    bloqueado_por_erro: bool,
    ultima_modificacao: Option<SystemTime>,
    ultima_checagem: Instant,
}

impl TodoApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configurar_tema(&cc.egui_ctx);

        let caminho = tarefas::caminho_padrao();
        let (lista, erro, bloqueado_por_erro) = match ListaTarefas::carregar(&caminho) {
            Ok(lista) => (lista, None, false),
            Err(e) => (
                ListaTarefas::new(),
                Some(format!(
                    "Erro ao carregar (gravação bloqueada para proteger seus dados): {e}"
                )),
                true,
            ),
        };
        let ultima_modificacao = obter_mtime(&caminho);

        Self {
            caminho,
            lista,
            novo_titulo: String::new(),
            filtro: Filtro::Todas,
            fixada: false,
            erro,
            bloqueado_por_erro,
            ultima_modificacao,
            ultima_checagem: Instant::now(),
        }
    }

    fn salvar(&mut self) {
        if self.bloqueado_por_erro {
            return;
        }
        match self.lista.salvar(&self.caminho) {
            Ok(()) => {
                self.ultima_modificacao = obter_mtime(&self.caminho);
                self.erro = None;
            }
            Err(e) => {
                self.erro = Some(format!("Erro ao salvar: {e}"));
            }
        }
    }

    fn sincronizar_se_modificado(&mut self) {
        if self.ultima_checagem.elapsed() < Duration::from_secs(1) {
            return;
        }
        self.ultima_checagem = Instant::now();

        let atual = obter_mtime(&self.caminho);
        if atual != self.ultima_modificacao {
            self.ultima_modificacao = atual;
            match ListaTarefas::carregar(&self.caminho) {
                Ok(lista) => {
                    self.lista = lista;
                    self.erro = None;
                    self.bloqueado_por_erro = false;
                }
                Err(e) => {
                    self.erro = Some(format!(
                        "Erro ao recarregar (gravação bloqueada para proteger seus dados): {e}"
                    ));
                    self.bloqueado_por_erro = true;
                }
            }
        }
    }

    fn adicionar_tarefa(&mut self) {
        if self.bloqueado_por_erro {
            return;
        }
        let titulo = self.novo_titulo.trim().to_string();
        if titulo.is_empty() {
            return;
        }
        self.lista.adicionar(titulo);
        self.novo_titulo.clear();
        self.salvar();
    }

    fn alternar_fixar(&mut self, ctx: &egui::Context) {
        self.fixada = !self.fixada;
        let nivel = if self.fixada {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        };
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(nivel));
    }
}

fn obter_mtime(caminho: &PathBuf) -> Option<SystemTime> {
    fs::metadata(caminho).ok()?.modified().ok()
}

fn configurar_tema(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = PRETO;
    visuals.window_fill = PRETO;
    visuals.faint_bg_color = Color32::from_rgb(16, 16, 16);
    visuals.extreme_bg_color = Color32::from_rgb(18, 18, 18);
    visuals.override_text_color = Some(BRANCO);

    visuals.widgets.inactive.bg_fill = BOTAO_INATIVO;
    visuals.widgets.inactive.weak_bg_fill = BOTAO_INATIVO;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(56, 56, 56));
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, BRANCO);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(28, 28, 28);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(28, 28, 28);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BRANCO);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, BRANCO);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = Color32::from_rgb(38, 38, 38);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(38, 38, 38);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, BRANCO);
    visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, BRANCO);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    visuals.selection.bg_fill = BRANCO;
    visuals.selection.stroke = Stroke::new(1.0_f32, PRETO);

    ctx.set_visuals(visuals);
}

fn botao_filtro(ui: &mut egui::Ui, texto: &str, selecionado: bool) -> egui::Response {
    let (fundo, cor_texto, borda) = if selecionado {
        (BRANCO, PRETO, Stroke::new(1.0_f32, BRANCO))
    } else {
        (BOTAO_INATIVO, BRANCO, Stroke::new(1.0_f32, BORDA_BOTAO))
    };

    ui.add(
        Button::new(RichText::new(texto).size(12.5).color(cor_texto))
            .fill(fundo)
            .stroke(borda)
            .corner_radius(CornerRadius::same(8))
            .min_size(egui::vec2(0.0, 26.0)),
    )
}

impl eframe::App for TodoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.sincronizar_se_modificado();
        ctx.request_repaint_after(Duration::from_secs(1));

        egui::TopBottomPanel::top("cabecalho")
            .show_separator_line(false)
            .frame(Frame::new().fill(PRETO).inner_margin(Margin {
                left: 16,
                right: 16,
                top: 16,
                bottom: 8,
            }))
            .show(ctx, |ui| {
                // Cabeçalho
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("TO-DO").size(22.0).strong().color(BRANCO));
                        let pendentes = self.lista.filtrar(Filtro::Pendentes).len();
                        let resumo = if pendentes == 1 {
                            "1 pendente".to_string()
                        } else {
                            format!("{pendentes} pendentes")
                        };
                        ui.label(RichText::new(resumo).size(12.0).color(CINZA_TEXTO));
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (texto, fundo, cor_texto, borda) = if self.fixada {
                            ("Fixado", BRANCO, PRETO, Stroke::new(1.0_f32, BRANCO))
                        } else {
                            (
                                "Fixar no topo",
                                BOTAO_INATIVO,
                                BRANCO,
                                Stroke::new(1.0_f32, BORDA_BOTAO),
                            )
                        };
                        let botao = Button::new(RichText::new(texto).size(12.5).color(cor_texto))
                            .fill(fundo)
                            .stroke(borda)
                            .corner_radius(CornerRadius::same(8))
                            .min_size(egui::vec2(0.0, 30.0));
                        if ui
                            .add(botao)
                            .on_hover_text("Mantém a janela acima das outras")
                            .clicked()
                        {
                            self.alternar_fixar(ctx);
                        }
                    });
                });

                ui.add_space(12.0);

                // Barra para adicionar nova tarefa (altura fixa de 36px)
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 36.0),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        let botao_add =
                            Button::new(RichText::new("+").size(18.0).strong().color(PRETO))
                                .fill(BRANCO)
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(8))
                                .min_size(egui::vec2(38.0, 34.0));
                        if ui
                            .add(botao_add)
                            .on_hover_text("Adicionar tarefa")
                            .clicked()
                        {
                            self.adicionar_tarefa();
                        }

                        let campo = TextEdit::singleline(&mut self.novo_titulo)
                            .hint_text("Nova tarefa...")
                            .margin(Margin::symmetric(10, 8))
                            .desired_width(f32::INFINITY);
                        let resposta = ui.add(campo);
                        if resposta.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            self.adicionar_tarefa();
                            resposta.request_focus();
                        }
                    },
                );

                ui.add_space(10.0);

                // Barra de filtros
                let tem_concluidas = !self.lista.filtrar(Filtro::Concluidas).is_empty();
                ui.horizontal(|ui| {
                    if botao_filtro(ui, "Todas", self.filtro == Filtro::Todas).clicked() {
                        self.filtro = Filtro::Todas;
                    }
                    if botao_filtro(ui, "Pendentes", self.filtro == Filtro::Pendentes).clicked() {
                        self.filtro = Filtro::Pendentes;
                    }
                    if botao_filtro(ui, "Concluídas", self.filtro == Filtro::Concluidas).clicked()
                    {
                        self.filtro = Filtro::Concluidas;
                    }

                    if tem_concluidas {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let limpar = Button::new(
                                RichText::new("Limpar feitas").size(11.5).color(CINZA_TEXTO),
                            )
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE);
                            if ui.add(limpar).clicked() && !self.bloqueado_por_erro {
                                self.lista.limpar_concluidas();
                                self.salvar();
                            }
                        });
                    }
                });
            });

        if let Some(erro) = &self.erro {
            egui::TopBottomPanel::bottom("erro")
                .show_separator_line(false)
                .frame(Frame::new().fill(PRETO).inner_margin(Margin {
                    left: 16,
                    right: 16,
                    top: 4,
                    bottom: 12,
                }))
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new(erro)
                            .size(11.5)
                            .color(Color32::from_rgb(235, 110, 110)),
                    );
                });
        }

        egui::CentralPanel::default()
            .frame(Frame::new().fill(PRETO).inner_margin(Margin {
                left: 16,
                right: 16,
                top: 4,
                bottom: 16,
            }))
            .show(ctx, |ui| {
                // Lista de cards
                let mut acao: Option<Acao> = None;
                let total = self.lista.itens().len();

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let visiveis = self.lista.filtrar(self.filtro);

                        if visiveis.is_empty() {
                            let msg = if total == 0 {
                                "Nenhuma tarefa ainda.\nAdicione uma acima para começar."
                            } else {
                                "Nenhuma tarefa neste filtro."
                            };
                            ui.add_space(40.0);
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new(msg).size(13.5).color(CINZA_TEXTO));
                            });
                            return;
                        }

                        for tarefa in visiveis {
                            let (card_bg, borda) = if tarefa.concluida {
                                (CARD_CONCLUIDO, BORDA_CONCLUIDA)
                            } else {
                                (CARD_PENDENTE, BORDA_PENDENTE)
                            };

                            Frame::new()
                                .fill(card_bg)
                                .stroke(Stroke::new(1.0_f32, borda))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(Margin::symmetric(12, 10))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        let mut marcada = tarefa.concluida;
                                        if ui.checkbox(&mut marcada, "").changed() {
                                            acao = Some(Acao::Alternar(tarefa.id));
                                        }

                                        let mut texto = RichText::new(&tarefa.titulo).size(15.0);
                                        if tarefa.concluida {
                                            texto = texto.color(CINZA_CONCLUIDA).strikethrough();
                                        } else {
                                            texto = texto.color(BRANCO);
                                        }

                                        let largura_texto = (ui.available_width() - 30.0).max(60.0);
                                        ui.vertical(|ui| {
                                            ui.set_width(largura_texto);
                                            ui.add(egui::Label::new(texto).wrap());
                                            let legenda_data = match &tarefa.criada_em {
                                                Some(data) => format!(
                                                    "Criada em {}",
                                                    tarefas::formatar_data_local(data)
                                                ),
                                                None => "Sem data registrada".to_string(),
                                            };
                                            ui.add_space(2.0);
                                            ui.label(
                                                RichText::new(legenda_data)
                                                    .size(11.0)
                                                    .color(Color32::from_rgb(130, 130, 130)),
                                            );
                                        });

                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                let remover = Button::new(
                                                    RichText::new("×")
                                                        .size(16.0)
                                                        .color(CINZA_TEXTO),
                                                )
                                                .fill(Color32::TRANSPARENT)
                                                .stroke(Stroke::NONE)
                                                .min_size(egui::vec2(22.0, 22.0));
                                                if ui
                                                    .add(remover)
                                                    .on_hover_text("Remover tarefa")
                                                    .clicked()
                                                {
                                                    acao = Some(Acao::Remover(tarefa.id));
                                                }
                                            },
                                        );
                                    });
                                });

                            ui.add_space(8.0);
                        }
                    });

                if let Some(acao) = acao
                    && !self.bloqueado_por_erro
                {
                    match acao {
                        Acao::Alternar(id) => {
                            self.lista.alternar(id);
                            self.salvar();
                        }
                        Acao::Remover(id) => {
                            self.lista.remover(id);
                            self.salvar();
                        }
                    }
                }
            });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("TO-DO")
            .with_inner_size([380.0, 540.0])
            .with_min_inner_size([300.0, 320.0]),
        ..Default::default()
    };

    eframe::run_native(
        "TO-DO",
        options,
        Box::new(|cc| Ok(Box::new(TodoApp::new(cc)))),
    )
}
