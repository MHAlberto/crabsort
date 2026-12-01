#![allow(clippy::literal_string_with_formatting_args)]

use crate::theme::{self, palette};
use crapsort_application::{ExecutePlanUseCase, PlanUseCase, RollbackUseCase};
use crapsort_domain::{
    BatchRecord, ConfigRepository, ExtensionRule, ExtractorKind, FolderIconKind, HistoryRepository,
    OrganizationPlan, PlannedAction, Profile, ReleaseInfo, RulesConfig, UpdateChecker,
    default_config,
};
use crapsort_infrastructure::{
    CachedMetadataExtractor, CompositeMetadataExtractor, GitHubUpdateChecker, LocalFileScanner,
    LocalFileSystem, SqliteHistoryRepository, TomlConfigRepository,
};
use iced::widget::{
    Column, Row, Space, button, column, container, horizontal_rule, pick_list, row, scrollable,
    text, text_input,
};
use iced::{Alignment, Element, Length, Task, Theme};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarMode {
    Basic,
    Advanced,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffFilter {
    All,
    Move,
    Protected,
    Collision,
    Skip,
}

impl DiffFilter {
    fn matches(self, action: PlannedAction) -> bool {
        match self {
            Self::All => true,
            Self::Move => action == PlannedAction::Move,
            Self::Protected => action == PlannedAction::ProtectedProject,
            Self::Collision => action == PlannedAction::Collision,
            Self::Skip => action == PlannedAction::Skip,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtractorChoice {
    PdfMeta,
    OfficeXml,
    FilenameRegex,
    None,
}

impl ExtractorChoice {
    const ALL: [Self; 4] = [
        Self::PdfMeta,
        Self::OfficeXml,
        Self::FilenameRegex,
        Self::None,
    ];

    fn to_kind(self) -> ExtractorKind {
        match self {
            Self::PdfMeta => ExtractorKind::PdfMeta,
            Self::OfficeXml => ExtractorKind::OfficeXml,
            Self::FilenameRegex => ExtractorKind::FilenameRegex,
            Self::None => ExtractorKind::None,
        }
    }
}

impl std::fmt::Display for ExtractorChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PdfMeta => f.write_str("pdf_meta"),
            Self::OfficeXml => f.write_str("office_xml"),
            Self::FilenameRegex => f.write_str("filename_regex"),
            Self::None => f.write_str("none"),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    // Navegación y perfiles
    SwitchSidebarMode(SidebarMode),
    SelectProfile(String),

    // Carpeta y Dry-Run
    PickFolderRequested,
    FolderPicked(Option<PathBuf>),
    RescanRequested,
    PlanComputed(Result<OrganizationPlan, String>),

    // Ejecución y Rollback
    ExecutePlanRequested,
    PlanExecuted(Result<BatchRecord, String>),
    RollbackBatchRequested(Uuid),
    BatchRolledBack(Result<BatchRecord, String>),
    HistoryLoaded(Result<Vec<BatchRecord>, String>),

    // Inspector (columna derecha)
    SelectOperation(Uuid),
    InspectorAuthorChanged(String),
    InspectorTitleChanged(String),
    InspectorCategoryChanged(String),
    InspectorYearChanged(String),
    ApplyInspectorChanges,

    // Editor de reglas avanzadas (columna izquierda)
    RuleExtChanged(String),
    RuleCategoryChanged(String),
    RuleTemplateChanged(String),
    RuleRegexChanged(String),
    RuleExtractorChanged(ExtractorChoice),
    AddCustomRuleRequested,
    DeleteRuleRequested(String),

    // Búsqueda y filtros del Diff (columna central)
    DiffSearchChanged(String),
    DiffFilterChanged(DiffFilter),

    // Auto-Updater
    UpdateChecked(Option<ReleaseInfo>),
}

pub struct CrapSortApp {
    config_repo: TomlConfigRepository,
    history_path: PathBuf,
    config: RulesConfig,
    sidebar_mode: SidebarMode,

    selected_folder: Option<PathBuf>,
    plan: Option<OrganizationPlan>,
    selected_op_id: Option<Uuid>,
    batches: Vec<BatchRecord>,

    // Estado de campos del Inspector
    inspector_author: String,
    inspector_title: String,
    inspector_category: String,
    inspector_year: String,

    // Estado del formulario de regla personalizada (Modo Avanzado)
    new_rule_ext: String,
    new_rule_category: String,
    new_rule_template: String,
    new_rule_regex: String,
    new_rule_extractor: ExtractorChoice,

    // Filtros en vivo del Diff
    diff_search: String,
    diff_filter: DiffFilter,

    // Estado HUD
    busy: bool,
    status_message: String,
    available_update: Option<ReleaseInfo>,
}

impl CrapSortApp {
    pub fn new() -> (Self, Task<Message>) {
        let config_repo = TomlConfigRepository::new(TomlConfigRepository::default_config_path());
        let history_path = TomlConfigRepository::default_history_path();

        let config = config_repo
            .load_config()
            .unwrap_or_else(|_| default_config());

        let app = Self {
            config_repo,
            history_path: history_path.clone(),
            config,
            sidebar_mode: SidebarMode::Basic,
            selected_folder: None,
            plan: None,
            selected_op_id: None,
            batches: Vec::new(),
            inspector_author: String::new(),
            inspector_title: String::new(),
            inspector_category: String::new(),
            inspector_year: String::new(),
            new_rule_ext: ".mnota".to_string(),
            new_rule_category: "Notas_Custom".to_string(),
            new_rule_template: "{categoria}/{anio}/{nombre_original}.{ext}".to_string(),
            new_rule_regex: String::new(),
            new_rule_extractor: ExtractorChoice::FilenameRegex,
            diff_search: String::new(),
            diff_filter: DiffFilter::All,
            busy: false,
            status_message: "Listo. Selecciona una carpeta para generar el Dry-Run Diff."
                .to_string(),
            available_update: None,
        };

        let load_history_task = Task::perform(
            async move {
                let repo =
                    SqliteHistoryRepository::open(&history_path).map_err(|e| e.to_string())?;
                repo.list_batches(10).map_err(|e| e.to_string())
            },
            Message::HistoryLoaded,
        );

        let update_task = Task::perform(
            async move {
                let checker = GitHubUpdateChecker::default();
                checker
                    .check_for_update(env!("CARGO_PKG_VERSION"))
                    .ok()
                    .flatten()
            },
            Message::UpdateChecked,
        );

        (app, Task::batch([load_history_task, update_task]))
    }

    pub fn theme(&self) -> Theme {
        theme::precision_hud_theme()
    }

    fn active_profile(&self) -> Profile {
        self.config
            .active_profile()
            .cloned()
            .unwrap_or_else(|_| default_config().profiles.remove(0))
    }

    fn trigger_scan(&mut self) -> Task<Message> {
        let Some(folder) = self.selected_folder.clone() else {
            return Task::none();
        };
        let profile = self.active_profile();
        let cache_path = TomlConfigRepository::default_metadata_cache_path();
        self.busy = true;
        self.status_message = format!("Escaneando '{}'...", folder.display());

        Task::perform(
            async move {
                match CachedMetadataExtractor::open(CompositeMetadataExtractor::new(), &cache_path)
                {
                    Ok(cached) => {
                        let planner = PlanUseCase::new(
                            LocalFileScanner::new(),
                            cached,
                            LocalFileSystem::new(),
                        );
                        planner
                            .build_plan(&folder, &profile)
                            .map_err(|e| e.to_string())
                    }
                    Err(_) => {
                        let planner = PlanUseCase::new(
                            LocalFileScanner::new(),
                            CompositeMetadataExtractor::new(),
                            LocalFileSystem::new(),
                        );
                        planner
                            .build_plan(&folder, &profile)
                            .map_err(|e| e.to_string())
                    }
                }
            },
            Message::PlanComputed,
        )
    }

    fn sync_inspector_from_selection(&mut self) {
        let Some(op_id) = self.selected_op_id else {
            return;
        };
        let Some(plan) = &self.plan else {
            return;
        };
        if let Some(op) = plan.operations.iter().find(|o| o.id == op_id) {
            self.inspector_author = op.metadata.author.clone().unwrap_or_default();
            self.inspector_title = op.metadata.title.clone().unwrap_or_default();
            self.inspector_category = op
                .metadata
                .category_override
                .clone()
                .unwrap_or_else(|| op.category.clone());
            self.inspector_year = op.metadata.year.map(|y| y.to_string()).unwrap_or_default();
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SwitchSidebarMode(mode) => {
                self.sidebar_mode = mode;
                Task::none()
            }
            Message::SelectProfile(profile_id) => {
                self.config.active_profile_id = profile_id;
                let _ = self.config_repo.save_config(&self.config);
                self.selected_op_id = None;
                self.trigger_scan()
            }
            Message::PickFolderRequested => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .set_title("Seleccionar carpeta para organizar con CrapSort")
                        .pick_folder()
                        .await
                        .map(|handle| handle.path().to_path_buf())
                },
                Message::FolderPicked,
            ),
            Message::FolderPicked(Some(path)) => {
                self.selected_folder = Some(path);
                self.selected_op_id = None;
                self.trigger_scan()
            }
            Message::FolderPicked(None) => Task::none(),
            Message::RescanRequested => self.trigger_scan(),
            Message::PlanComputed(result) => {
                self.busy = false;
                match result {
                    Ok(plan) => {
                        let mb = (plan.metrics.total_bytes as f64) / (1024.0 * 1024.0);
                        self.status_message = format!(
                            "Dry-Run ({} ms · {:.0} arch/s · {:.2} MB): {} a mover, {} proyectos, {} colisiones, {} omitidos.",
                            plan.metrics.total_duration_ms,
                            plan.metrics.files_per_second,
                            mb,
                            plan.movable_count(),
                            plan.protected_count(),
                            plan.collision_count(),
                            plan.skipped_count()
                        );
                        self.selected_op_id = plan.operations.first().map(|op| op.id);
                        self.plan = Some(plan);
                        self.sync_inspector_from_selection();
                    }
                    Err(err) => {
                        self.status_message = format!("Error en escaneo: {err}");
                    }
                }
                Task::none()
            }
            Message::ExecutePlanRequested => {
                let Some(plan) = self.plan.clone() else {
                    return Task::none();
                };
                if plan.movable_count() == 0 {
                    self.status_message = "No hay archivos ejecutables en el plan actual.".into();
                    return Task::none();
                }
                self.busy = true;
                self.status_message =
                    "Aplicando movimientos y registrando lote en SQLite...".into();
                let history_path = self.history_path.clone();

                Task::perform(
                    async move {
                        let repo = SqliteHistoryRepository::open(&history_path)
                            .map_err(|e| e.to_string())?;
                        let executor = ExecutePlanUseCase::new(LocalFileSystem::new(), repo);
                        executor.execute(&plan).map_err(|e| e.to_string())
                    },
                    Message::PlanExecuted,
                )
            }
            Message::PlanExecuted(result) => {
                self.busy = false;
                match result {
                    Ok(batch) => {
                        self.status_message = format!(
                            "Lote {} aplicado ({} archivos movidos). Disponible para Rollback.",
                            &batch.id.to_string()[..8],
                            batch.moves.len()
                        );
                        self.batches.insert(0, batch);
                        self.trigger_scan()
                    }
                    Err(err) => {
                        self.status_message = format!("Error al aplicar cambios: {err}");
                        Task::none()
                    }
                }
            }
            Message::RollbackBatchRequested(batch_id) => {
                self.busy = true;
                self.status_message = format!("Revirtiendo lote {}...", &batch_id.to_string()[..8]);
                let history_path = self.history_path.clone();

                Task::perform(
                    async move {
                        let repo = SqliteHistoryRepository::open(&history_path)
                            .map_err(|e| e.to_string())?;
                        let rollback = RollbackUseCase::new(LocalFileSystem::new(), repo);
                        rollback.rollback(batch_id).map_err(|e| e.to_string())
                    },
                    Message::BatchRolledBack,
                )
            }
            Message::BatchRolledBack(result) => {
                self.busy = false;
                match result {
                    Ok(batch) => {
                        self.status_message = format!(
                            "Rollback completado para lote {} ({} elementos restaurados).",
                            &batch.id.to_string()[..8],
                            batch.moves.len()
                        );
                        if let Some(existing) = self.batches.iter_mut().find(|b| b.id == batch.id) {
                            existing.rolled_back = true;
                        }
                        self.trigger_scan()
                    }
                    Err(err) => {
                        self.status_message = format!("Error en Rollback: {err}");
                        Task::none()
                    }
                }
            }
            Message::HistoryLoaded(Ok(batches)) => {
                self.batches = batches;
                Task::none()
            }
            Message::HistoryLoaded(Err(_)) => Task::none(),
            Message::SelectOperation(id) => {
                self.selected_op_id = Some(id);
                self.sync_inspector_from_selection();
                Task::none()
            }
            Message::InspectorAuthorChanged(v) => {
                self.inspector_author = v;
                Task::none()
            }
            Message::InspectorTitleChanged(v) => {
                self.inspector_title = v;
                Task::none()
            }
            Message::InspectorCategoryChanged(v) => {
                self.inspector_category = v;
                Task::none()
            }
            Message::InspectorYearChanged(v) => {
                self.inspector_year = v;
                Task::none()
            }
            Message::ApplyInspectorChanges => {
                let profile = self.active_profile();
                let (Some(op_id), Some(plan)) = (self.selected_op_id, self.plan.as_mut()) else {
                    return Task::none();
                };
                if let Some(op) = plan.operations.iter().find(|o| o.id == op_id) {
                    let mut meta = op.metadata.clone();
                    meta.author = non_empty(&self.inspector_author);
                    meta.title = non_empty(&self.inspector_title);
                    meta.category_override = non_empty(&self.inspector_category);
                    meta.year = self.inspector_year.trim().parse::<u16>().ok();

                    let planner = PlanUseCase::new(
                        LocalFileScanner::new(),
                        CompositeMetadataExtractor::new(),
                        LocalFileSystem::new(),
                    );
                    if let Err(err) = planner.recompute_with_metadata(plan, &profile, op_id, meta) {
                        self.status_message = format!("Error al recalcular destino: {err}");
                    } else {
                        self.status_message =
                            "Metadatos actualizados en el Dry-Run Diff.".to_string();
                    }
                }
                Task::none()
            }
            Message::RuleExtChanged(v) => {
                self.new_rule_ext = v;
                Task::none()
            }
            Message::RuleCategoryChanged(v) => {
                self.new_rule_category = v;
                Task::none()
            }
            Message::RuleTemplateChanged(v) => {
                self.new_rule_template = v;
                Task::none()
            }
            Message::RuleRegexChanged(v) => {
                self.new_rule_regex = v;
                Task::none()
            }
            Message::RuleExtractorChanged(choice) => {
                self.new_rule_extractor = choice;
                Task::none()
            }
            Message::AddCustomRuleRequested => {
                let exts: Vec<String> = self
                    .new_rule_ext
                    .split([',', ' '])
                    .map(ExtensionRule::normalize_extension)
                    .filter(|s| !s.is_empty())
                    .collect();

                if exts.is_empty() {
                    self.status_message = "Indica al menos una extensión (ej. .mnota).".into();
                    return Task::none();
                }

                let rule_id = format!("custom_{}", exts.join("_"));
                let new_rule = ExtensionRule {
                    id: rule_id,
                    name: format!("Custom ({})", exts.join(", ")),
                    extensions: exts,
                    category: if self.new_rule_category.trim().is_empty() {
                        "Personalizado".into()
                    } else {
                        self.new_rule_category.trim().to_string()
                    },
                    extractor: self.new_rule_extractor.to_kind(),
                    destination_template: self.new_rule_template.trim().to_string(),
                    filename_regex: non_empty(&self.new_rule_regex),
                    enabled: true,
                    priority: 50,
                };

                let active_id = self.config.active_profile_id.clone();
                match self.config.add_custom_rule(&active_id, new_rule) {
                    Ok(()) => {
                        let _ = self.config_repo.save_config(&self.config);
                        self.status_message = "Regla personalizada guardada en reglas.toml.".into();
                        self.trigger_scan()
                    }
                    Err(err) => {
                        self.status_message = format!("Regla inválida: {err}");
                        Task::none()
                    }
                }
            }
            Message::DeleteRuleRequested(rule_id) => {
                let active_id = self.config.active_profile_id.clone();
                if let Ok(profile) = self.config.profile_mut(&active_id)
                    && profile.remove_rule(&rule_id)
                {
                    let _ = self.config_repo.save_config(&self.config);
                    self.status_message = format!("Regla '{rule_id}' eliminada de reglas.toml.");
                    return self.trigger_scan();
                }
                Task::none()
            }
            Message::DiffSearchChanged(query) => {
                self.diff_search = query;
                Task::none()
            }
            Message::DiffFilterChanged(filter) => {
                self.diff_filter = filter;
                Task::none()
            }
            Message::UpdateChecked(info) => {
                self.available_update = info;
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let top_bar = self.view_top_bar();
        let left_col = self.view_left_sidebar();
        let center_col = self.view_center_diff();
        let right_col = self.view_right_inspector();

        let body = row![left_col, center_col, right_col]
            .spacing(12)
            .height(Length::Fill);

        container(column![top_bar, body].spacing(12))
            .padding(12)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::root_container)
            .into()
    }

    fn view_top_bar(&self) -> Element<'_, Message> {
        let brand = row![
            text("CRAPSORT").size(18).color(palette::CYAN),
            text(format!("v{} // PRECISION HUD", env!("CARGO_PKG_VERSION")))
                .size(12)
                .color(palette::TEXT_MUTED),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        let update_badge: Element<'_, Message> = if let Some(rel) = &self.available_update {
            container(
                text(format!(
                    "↑ Nueva versión v{} en GitHub Releases",
                    rel.version
                ))
                .size(12)
                .color(palette::CYAN),
            )
            .padding([4, 10])
            .style(theme::badge_container(palette::CYAN))
            .into()
        } else {
            Space::with_width(Length::Shrink).into()
        };

        let latest_undo: Element<'_, Message> =
            if let Some(batch) = self.batches.iter().find(|b| !b.rolled_back) {
                let mut btn = button(text("Deshacer último lote").size(12))
                    .padding([6, 12])
                    .style(theme::danger_button);
                if !self.busy {
                    btn = btn.on_press(Message::RollbackBatchRequested(batch.id));
                }
                btn.into()
            } else {
                Space::with_width(Length::Shrink).into()
            };

        container(
            row![
                brand,
                Space::with_width(Length::Fill),
                update_badge,
                latest_undo,
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .padding([10, 14])
        .width(Length::Fill)
        .style(theme::panel_container)
        .into()
    }

    fn view_left_sidebar(&self) -> Element<'_, Message> {
        let mode_tabs = row![
            button(text("Básico").size(12))
                .width(Length::Fill)
                .padding([6, 8])
                .style(theme::profile_item_button(
                    self.sidebar_mode == SidebarMode::Basic
                ))
                .on_press(Message::SwitchSidebarMode(SidebarMode::Basic)),
            button(text("Avanzado").size(12))
                .width(Length::Fill)
                .padding([6, 8])
                .style(theme::profile_item_button(
                    self.sidebar_mode == SidebarMode::Advanced
                ))
                .on_press(Message::SwitchSidebarMode(SidebarMode::Advanced)),
        ]
        .spacing(6);

        let content: Element<'_, Message> = match self.sidebar_mode {
            SidebarMode::Basic => {
                let mut list = Column::new().spacing(8);
                for profile in &self.config.profiles {
                    let is_active = profile.id == self.config.active_profile_id;
                    let item = button(
                        column![
                            text(&profile.name).size(14),
                            text(&profile.description)
                                .size(11)
                                .color(palette::TEXT_MUTED),
                            text(format!("{} reglas activas", profile.rules.len()))
                                .size(10)
                                .color(if is_active {
                                    palette::CYAN
                                } else {
                                    palette::EMERALD
                                }),
                        ]
                        .spacing(4),
                    )
                    .width(Length::Fill)
                    .padding(10)
                    .style(theme::profile_item_button(is_active))
                    .on_press(Message::SelectProfile(profile.id.clone()));
                    list = list.push(item);
                }
                scrollable(list).height(Length::Fill).into()
            }
            SidebarMode::Advanced => {
                let active = self.active_profile();
                let form = column![
                    text(format!("Editor de Reglas ({})", active.name))
                        .size(13)
                        .color(palette::CYAN),
                    text("Extensión (ej. .mnota, .crap)")
                        .size(11)
                        .color(palette::TEXT_MUTED),
                    text_input(".mnota", &self.new_rule_ext)
                        .on_input(Message::RuleExtChanged)
                        .style(theme::hud_input)
                        .size(12),
                    text("Categoría").size(11).color(palette::TEXT_MUTED),
                    text_input("Notas_Custom", &self.new_rule_category)
                        .on_input(Message::RuleCategoryChanged)
                        .style(theme::hud_input)
                        .size(12),
                    text("Extractor").size(11).color(palette::TEXT_MUTED),
                    pick_list(
                        &ExtractorChoice::ALL[..],
                        Some(self.new_rule_extractor),
                        Message::RuleExtractorChanged,
                    )
                    .width(Length::Fill)
                    .text_size(12),
                    text("Plantilla destino")
                        .size(11)
                        .color(palette::TEXT_MUTED),
                    text_input(
                        "{categoria}/{anio}/{nombre_original}.{ext}",
                        &self.new_rule_template,
                    )
                    .on_input(Message::RuleTemplateChanged)
                    .style(theme::hud_input)
                    .size(12),
                    text("Regex opcional sobre nombre")
                        .size(11)
                        .color(palette::TEXT_MUTED),
                    text_input(
                        r"^(?P<autor>[^-]+)-(?P<anio>\d{4})-(?P<titulo>.+)$",
                        &self.new_rule_regex,
                    )
                    .on_input(Message::RuleRegexChanged)
                    .style(theme::hud_input)
                    .size(12),
                    button(text("+ Añadir / Actualizar Regla").size(12))
                        .width(Length::Fill)
                        .padding([8, 10])
                        .style(theme::primary_button)
                        .on_press(Message::AddCustomRuleRequested),
                    horizontal_rule(1),
                    text(format!("Config: {}", self.config_repo.path().display()))
                        .size(10)
                        .color(palette::TEXT_MUTED),
                    text("Reglas cargadas en reglas.toml")
                        .size(11)
                        .color(palette::TEXT_MUTED),
                ]
                .spacing(6);

                let mut existing = Column::new().spacing(4);
                for r in &active.rules {
                    let rule_id = r.id.clone();
                    existing = existing.push(
                        container(
                            row![
                                column![
                                    text(format!("{} → {}", r.extensions.join(", "), r.category))
                                        .size(11)
                                        .color(palette::TEXT_PRIMARY),
                                    text(r.destination_template.clone())
                                        .size(10)
                                        .color(palette::TEXT_MUTED),
                                ]
                                .spacing(2)
                                .width(Length::Fill),
                                button(text("×").size(12))
                                    .padding([2, 7])
                                    .style(theme::danger_button)
                                    .on_press(Message::DeleteRuleRequested(rule_id)),
                            ]
                            .spacing(6)
                            .align_y(Alignment::Center),
                        )
                        .padding(6)
                        .width(Length::Fill)
                        .style(theme::elevated_card),
                    );
                }

                scrollable(column![form, existing].spacing(8))
                    .height(Length::Fill)
                    .into()
            }
        };

        container(
            column![
                text("PERFILES Y REGLAS")
                    .size(12)
                    .color(palette::TEXT_MUTED),
                mode_tabs,
                horizontal_rule(1),
                content,
            ]
            .spacing(10),
        )
        .padding(10)
        .width(Length::Fixed(245.0))
        .height(Length::Fill)
        .style(theme::panel_container)
        .into()
    }

    fn view_center_diff(&self) -> Element<'_, Message> {
        let folder_label = self
            .selected_folder
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Ninguna carpeta seleccionada".to_string());

        let mut pick_btn = button(text("Seleccionar carpeta").size(13))
            .padding([8, 14])
            .style(theme::primary_button);
        if !self.busy {
            pick_btn = pick_btn.on_press(Message::PickFolderRequested);
        }

        let mut rescan_btn = button(text("Re-escanear").size(12))
            .padding([8, 12])
            .style(theme::secondary_button);
        if !self.busy && self.selected_folder.is_some() {
            rescan_btn = rescan_btn.on_press(Message::RescanRequested);
        }

        let can_apply = !self.busy && self.plan.as_ref().is_some_and(|p| p.movable_count() > 0);
        let mut apply_btn = button(text("Aplicar cambios").size(13))
            .padding([8, 14])
            .style(theme::primary_button);
        if can_apply {
            apply_btn = apply_btn.on_press(Message::ExecutePlanRequested);
        }

        let toolbar = row![
            pick_btn,
            rescan_btn,
            Space::with_width(Length::Fill),
            apply_btn,
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let status_strip = container(
            column![
                text(folder_label).size(12).color(palette::CYAN),
                text(&self.status_message)
                    .size(12)
                    .color(palette::TEXT_MUTED),
            ]
            .spacing(3),
        )
        .padding([8, 10])
        .width(Length::Fill)
        .style(theme::elevated_card);

        let metrics: Element<'_, Message> = if let Some(plan) = &self.plan {
            let filter_bar = row![
                text_input(
                    "Filtrar por archivo, categoría o destino...",
                    &self.diff_search
                )
                .on_input(Message::DiffSearchChanged)
                .style(theme::hud_input)
                .size(12)
                .width(Length::Fill),
                filter_button("Todos", DiffFilter::All, self.diff_filter),
                filter_button("Mover", DiffFilter::Move, self.diff_filter),
                filter_button("Proy.", DiffFilter::Protected, self.diff_filter),
                filter_button("Colis.", DiffFilter::Collision, self.diff_filter),
                filter_button("Skip", DiffFilter::Skip, self.diff_filter),
            ]
            .spacing(6)
            .align_y(Alignment::Center);

            column![
                row![
                    metric_pill("TOTAL", plan.total_count(), palette::TEXT_PRIMARY),
                    metric_pill("A MOVER", plan.movable_count(), palette::EMERALD),
                    metric_pill("PROYECTOS", plan.protected_count(), palette::AMBER),
                    metric_pill("COLISIONES", plan.collision_count(), palette::RED),
                    metric_pill("OMITIDOS", plan.skipped_count(), palette::TEXT_MUTED),
                ]
                .spacing(8),
                filter_bar,
            ]
            .spacing(8)
            .into()
        } else {
            Space::with_height(Length::Shrink).into()
        };

        let table_header = row![
            text("ARCHIVO")
                .size(11)
                .color(palette::TEXT_MUTED)
                .width(Length::FillPortion(3)),
            text("TIPO / META")
                .size(11)
                .color(palette::TEXT_MUTED)
                .width(Length::FillPortion(2)),
            text("RUTA DESTINO (DRY-RUN)")
                .size(11)
                .color(palette::TEXT_MUTED)
                .width(Length::FillPortion(4)),
        ]
        .padding([4, 10]);

        let diff_rows: Element<'_, Message> = if let Some(plan) = &self.plan {
            let query = self.diff_search.trim().to_ascii_lowercase();
            let mut list = Column::new().spacing(6);
            for op in &plan.operations {
                if !self.diff_filter.matches(op.action) {
                    continue;
                }
                let src_name = op
                    .source
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("?");
                let rel_dest = op
                    .destination
                    .strip_prefix(&plan.root_dir)
                    .unwrap_or(&op.destination)
                    .display()
                    .to_string();

                if !query.is_empty()
                    && !src_name.to_ascii_lowercase().contains(&query)
                    && !rel_dest.to_ascii_lowercase().contains(&query)
                    && !op.category.to_ascii_lowercase().contains(&query)
                {
                    continue;
                }

                let is_selected = self.selected_op_id == Some(op.id);
                let (tag, color) = match op.action {
                    PlannedAction::Move => ("MOVE", palette::EMERALD),
                    PlannedAction::ProtectedProject => ("PROYECTO", palette::AMBER),
                    PlannedAction::Collision => ("COLISIÓN", palette::RED),
                    PlannedAction::Skip => ("SKIP", palette::TEXT_MUTED),
                };

                let icon_badge = FolderIconKind::from_category(&op.category).ui_badge();
                let meta_summary = format!(
                    "{icon_badge} {}",
                    op.metadata
                        .pdf_classification
                        .map(|c| c.as_folder_label().to_string())
                        .unwrap_or_else(|| op.category.clone())
                );

                let row_btn = button(
                    row![
                        column![
                            text(src_name).size(12).color(palette::TEXT_PRIMARY),
                            container(text(tag).size(10).color(color))
                                .padding([1, 6])
                                .style(theme::badge_container(color)),
                        ]
                        .spacing(3)
                        .width(Length::FillPortion(3)),
                        text(meta_summary)
                            .size(11)
                            .color(palette::TEXT_MUTED)
                            .width(Length::FillPortion(2)),
                        text(rel_dest)
                            .size(11)
                            .color(if op.action == PlannedAction::Collision {
                                palette::RED
                            } else {
                                palette::CYAN
                            })
                            .width(Length::FillPortion(4)),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .padding([8, 10])
                .width(Length::Fill)
                .style(theme::diff_row_button(is_selected))
                .on_press(Message::SelectOperation(op.id));

                list = list.push(row_btn);
            }
            scrollable(list).height(Length::Fill).into()
        } else {
            container(
                text("Selecciona una carpeta para previsualizar el Diff sin tocar el disco.")
                    .size(13)
                    .color(palette::TEXT_MUTED),
            )
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
        };

        container(
            column![
                toolbar,
                status_strip,
                metrics,
                horizontal_rule(1),
                table_header,
                diff_rows,
            ]
            .spacing(10),
        )
        .padding(12)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::panel_container)
        .into()
    }

    fn view_right_inspector(&self) -> Element<'_, Message> {
        let selected_op = self.selected_op_id.and_then(|op_id| {
            self.plan
                .as_ref()
                .and_then(|plan| plan.operations.iter().find(|o| o.id == op_id))
        });

        let inspector_section: Element<'_, Message> = if let Some(op) = selected_op {
            let mut details = Column::new().spacing(6);
            let name = op
                .source
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("?");
            details = details.push(text(name).size(14).color(palette::CYAN));

            if let Some(pages) = op.metadata.page_count {
                details = details.push(
                    text(format!(
                        "Páginas: {pages} · Orientación: {:?}",
                        op.metadata.orientation
                    ))
                    .size(11)
                    .color(palette::TEXT_MUTED),
                );
            }
            if let Some(reason) = &op.reason {
                details = details.push(text(reason).size(11).color(palette::AMBER));
            }

            let editor = column![
                text("Autor").size(11).color(palette::TEXT_MUTED),
                text_input("Desconocido", &self.inspector_author)
                    .on_input(Message::InspectorAuthorChanged)
                    .style(theme::hud_input)
                    .size(12),
                text("Título").size(11).color(palette::TEXT_MUTED),
                text_input("Título del documento", &self.inspector_title)
                    .on_input(Message::InspectorTitleChanged)
                    .style(theme::hud_input)
                    .size(12),
                text("Categoría").size(11).color(palette::TEXT_MUTED),
                text_input("Categoría destino", &self.inspector_category)
                    .on_input(Message::InspectorCategoryChanged)
                    .style(theme::hud_input)
                    .size(12),
                text("Año").size(11).color(palette::TEXT_MUTED),
                text_input("2026", &self.inspector_year)
                    .on_input(Message::InspectorYearChanged)
                    .style(theme::hud_input)
                    .size(12),
                button(text("Recalcular destino en vivo").size(12))
                    .width(Length::Fill)
                    .padding([8, 10])
                    .style(theme::primary_button)
                    .on_press(Message::ApplyInspectorChanges),
            ]
            .spacing(6);

            column![details, horizontal_rule(1), editor]
                .spacing(8)
                .into()
        } else {
            text("Selecciona un archivo del Diff para editar Autor, Título o Categoría antes de moverlo.")
                .size(12)
                .color(palette::TEXT_MUTED)
                .into()
        };

        // Historial SQLite para Rollback
        let mut history_list = Column::new().spacing(6);
        for batch in self.batches.iter().take(5) {
            let short_id = &batch.id.to_string()[..8];
            let ts = batch.timestamp.format("%Y-%m-%d %H:%M").to_string();
            let status_row: Element<'_, Message> = if batch.rolled_back {
                text("REVERTIDO").size(10).color(palette::TEXT_MUTED).into()
            } else {
                let mut btn = button(text("Deshacer").size(11))
                    .padding([4, 8])
                    .style(theme::danger_button);
                if !self.busy {
                    btn = btn.on_press(Message::RollbackBatchRequested(batch.id));
                }
                btn.into()
            };

            history_list = history_list.push(
                container(
                    row![
                        column![
                            text(format!("#{short_id} · {} movs", batch.moves.len()))
                                .size(11)
                                .color(palette::TEXT_PRIMARY),
                            text(format!("{ts} · {}", batch.profile_id))
                                .size(10)
                                .color(palette::TEXT_MUTED),
                        ]
                        .spacing(2),
                        Space::with_width(Length::Fill),
                        status_row,
                    ]
                    .align_y(Alignment::Center),
                )
                .padding(8)
                .width(Length::Fill)
                .style(theme::elevated_card),
            );
        }

        container(
            column![
                text("INSPECTOR DE METADATOS")
                    .size(12)
                    .color(palette::TEXT_MUTED),
                horizontal_rule(1),
                inspector_section,
                Space::with_height(Length::Fixed(10.0)),
                horizontal_rule(1),
                text("HISTORIAL SQLITE (ROLLBACK)")
                    .size(12)
                    .color(palette::TEXT_MUTED),
                scrollable(history_list).height(Length::Fill),
            ]
            .spacing(8),
        )
        .padding(10)
        .width(Length::Fixed(280.0))
        .height(Length::Fill)
        .style(theme::panel_container)
        .into()
    }
}

fn filter_button(label: &str, target: DiffFilter, current: DiffFilter) -> Element<'_, Message> {
    button(text(label).size(11))
        .padding([5, 8])
        .style(theme::profile_item_button(current == target))
        .on_press(Message::DiffFilterChanged(target))
        .into()
}

fn metric_pill(label: &str, count: usize, color: iced::Color) -> Element<'_, Message> {
    container(
        Row::new()
            .push(text(label).size(10).color(palette::TEXT_MUTED))
            .push(text(count.to_string()).size(12).color(color))
            .spacing(6)
            .align_y(Alignment::Center),
    )
    .padding([4, 10])
    .style(theme::badge_container(color))
    .into()
}

fn non_empty(s: &str) -> Option<String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}
