#![allow(clippy::literal_string_with_formatting_args)]

use crate::icon;
use crate::theme::{self, ThemeMode};
use crapsort_application::{ExecutePlanUseCase, PlanUseCase, RollbackUseCase};
use crapsort_domain::{
    BatchRecord, ConfigRepository, ExtensionRule, ExtractorKind, FolderDepthPreset, FolderIconKind,
    HistoryRepository, OrganizationPlan, PlannedAction, Profile, ReleaseInfo, RulesConfig,
    UpdateChecker, default_config,
};
use crapsort_infrastructure::{
    CachedMetadataExtractor, CompositeMetadataExtractor, GitHubUpdateChecker, LocalFileScanner,
    LocalFileSystem, SqliteHistoryRepository, TomlConfigRepository,
};
use iced::widget::{
    Column, Row, Space, button, column, container, horizontal_rule, image, pick_list, row,
    scrollable, text, text_input,
};
use iced::{Alignment, Element, Length, Task, Theme};
use std::collections::BTreeMap;
use std::path::PathBuf;
use uuid::Uuid;

/// Las dos capas de experiencia de CrapSort:
/// - `Simple`: lista para usar el Día 1 (3 clics + vista visual de carpetas).
/// - `Studio`: personalización profunda (perfiles clonables, niveles, reglas custom e Inspector).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppLayer {
    Simple,
    Studio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudioTab {
    Profiles,
    Rules,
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
    // Capas y tema
    SwitchLayer(AppLayer),
    SwitchStudioTab(StudioTab),
    ToggleTheme,

    // Perfiles y diseño de carpetas
    SelectProfile(String),
    CloneActiveProfileRequested,
    ApplyDepthPreset(FolderDepthPreset),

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

    // Inspector (Studio derecha)
    SelectOperation(Uuid),
    InspectorAuthorChanged(String),
    InspectorTitleChanged(String),
    InspectorCategoryChanged(String),
    InspectorYearChanged(String),
    ApplyInspectorChanges,

    // Editor de reglas personalizadas (Studio izquierda)
    RuleExtChanged(String),
    RuleCategoryChanged(String),
    RuleTemplateChanged(String),
    RuleRegexChanged(String),
    RuleExtractorChanged(ExtractorChoice),
    AddCustomRuleRequested,
    DeleteRuleRequested(String),

    // Búsqueda y filtros del Diff
    DiffSearchChanged(String),
    DiffFilterChanged(DiffFilter),

    // Auto-Updater
    UpdateChecked(Option<ReleaseInfo>),
}

pub struct CrapSortApp {
    config_repo: TomlConfigRepository,
    history_path: PathBuf,
    config: RulesConfig,
    mascot: image::Handle,

    layer: AppLayer,
    studio_tab: StudioTab,
    theme_mode: ThemeMode,

    selected_folder: Option<PathBuf>,
    plan: Option<OrganizationPlan>,
    selected_op_id: Option<Uuid>,
    batches: Vec<BatchRecord>,

    // Campos del Inspector
    inspector_author: String,
    inspector_title: String,
    inspector_category: String,
    inspector_year: String,

    // Formulario de regla personalizada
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
            mascot: icon::mascot_handle(),
            layer: AppLayer::Simple,
            studio_tab: StudioTab::Profiles,
            theme_mode: ThemeMode::Dark,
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
            status_message:
                "Elige una carpeta y un perfil para previsualizar el orden sin tocar el disco."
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
        self.theme_mode.iced_theme()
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
            Message::SwitchLayer(layer) => {
                self.layer = layer;
                Task::none()
            }
            Message::SwitchStudioTab(tab) => {
                self.studio_tab = tab;
                Task::none()
            }
            Message::ToggleTheme => {
                self.theme_mode = match self.theme_mode {
                    ThemeMode::Dark => ThemeMode::Light,
                    ThemeMode::Light => ThemeMode::Dark,
                };
                Task::none()
            }
            Message::SelectProfile(profile_id) => {
                self.config.active_profile_id = profile_id;
                let _ = self.config_repo.save_config(&self.config);
                self.selected_op_id = None;
                self.trigger_scan()
            }
            Message::CloneActiveProfileRequested => {
                let active = self.active_profile();
                let count = self.config.profiles.len() + 1;
                let new_id = format!("{}_custom_{count}", active.id);
                let new_name = format!("{} (Custom {count})", active.name);
                let cloned = active.clone_as(new_id.clone(), new_name.clone());
                self.config.profiles.push(cloned);
                self.config.active_profile_id = new_id;
                let _ = self.config_repo.save_config(&self.config);
                self.status_message =
                    format!("Perfil '{new_name}' creado y listo para personalizar.");
                self.trigger_scan()
            }
            Message::ApplyDepthPreset(preset) => {
                let active_id = self.config.active_profile_id.clone();
                if let Ok(profile) = self.config.profile_mut(&active_id) {
                    profile.apply_depth_preset(preset);
                    let _ = self.config_repo.save_config(&self.config);
                    self.status_message =
                        format!("Diseño de carpetas actualizado a '{}'.", preset.template());
                    return self.trigger_scan();
                }
                Task::none()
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
                            "Dry-Run ({} ms · {:.0} arch/s · {:.2} MB): {} a mover · {} proyectos · {} colisiones.",
                            plan.metrics.total_duration_ms,
                            plan.metrics.files_per_second,
                            mb,
                            plan.movable_count(),
                            plan.protected_count(),
                            plan.collision_count()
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
                self.status_message = "Organizando archivos y registrando lote en SQLite...".into();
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
                            "¡Listo! {} archivos organizados (lote #{}). Puedes deshacer cuando quieras.",
                            batch.moves.len(),
                            &batch.id.to_string()[..8]
                        );
                        self.batches.insert(0, batch);
                        self.trigger_scan()
                    }
                    Err(err) => {
                        self.status_message = format!("Error al organizar: {err}");
                        Task::none()
                    }
                }
            }
            Message::RollbackBatchRequested(batch_id) => {
                self.busy = true;
                self.status_message =
                    format!("Revirtiendo lote #{}...", &batch_id.to_string()[..8]);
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
                            "Rollback completado: {} elementos restaurados a su lugar original.",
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
        let mode = self.theme_mode;
        let top_bar = self.view_top_bar();

        let body: Element<'_, Message> = match self.layer {
            AppLayer::Simple => row![self.view_simple_profiles(), self.view_simple_workspace()]
                .spacing(12)
                .height(Length::Fill)
                .into(),
            AppLayer::Studio => row![
                self.view_studio_sidebar(),
                self.view_studio_diff(),
                self.view_studio_inspector(),
            ]
            .spacing(12)
            .height(Length::Fill)
            .into(),
        };

        container(column![top_bar, body].spacing(12))
            .padding(12)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::root_container(mode))
            .into()
    }

    /// Barra superior rediseñada con el icono de la mascota, selector de 2 capas, tema y rollback.
    fn view_top_bar(&self) -> Element<'_, Message> {
        let mode = self.theme_mode;
        let t = mode.tokens();

        let brand = row![
            image(self.mascot.clone())
                .width(Length::Fixed(30.0))
                .height(Length::Fixed(30.0)),
            column![
                text("CrapSort").size(16).color(t.text),
                text(format!("v{} · 100% Rust", env!("CARGO_PKG_VERSION")))
                    .size(10)
                    .color(t.muted),
            ]
            .spacing(1),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        let layer_switch = container(
            row![
                button(text("Simple (Día 1)").size(12))
                    .padding([6, 12])
                    .style(theme::selectable_item(mode, self.layer == AppLayer::Simple))
                    .on_press(Message::SwitchLayer(AppLayer::Simple)),
                button(text("Studio (Personalizado)").size(12))
                    .padding([6, 12])
                    .style(theme::selectable_item(mode, self.layer == AppLayer::Studio))
                    .on_press(Message::SwitchLayer(AppLayer::Studio)),
            ]
            .spacing(6),
        );

        let update_badge: Element<'_, Message> = if let Some(rel) = &self.available_update {
            container(
                text(format!("↑ v{} disponible", rel.version))
                    .size(11)
                    .color(t.accent),
            )
            .padding([4, 10])
            .style(theme::badge_container(t.accent))
            .into()
        } else {
            Space::with_width(Length::Shrink).into()
        };

        let theme_label = match mode {
            ThemeMode::Dark => "Claro",
            ThemeMode::Light => "Oscuro",
        };
        let theme_btn = button(text(theme_label).size(11))
            .padding([6, 10])
            .style(theme::secondary_button(mode))
            .on_press(Message::ToggleTheme);

        let latest_undo: Element<'_, Message> =
            if let Some(batch) = self.batches.iter().find(|b| !b.rolled_back) {
                let mut btn = button(text("Deshacer lote").size(12))
                    .padding([6, 12])
                    .style(theme::danger_button(mode));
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
                layer_switch,
                Space::with_width(Length::Fill),
                update_badge,
                theme_btn,
                latest_undo,
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .padding([10, 14])
        .width(Length::Fill)
        .style(theme::panel_container(mode))
        .into()
    }

    // ==================== CAPA SIMPLE (DÍA 1) ====================

    fn view_simple_profiles(&self) -> Element<'_, Message> {
        let mode = self.theme_mode;
        let t = mode.tokens();

        let mut list = Column::new().spacing(8);
        for profile in &self.config.profiles {
            let is_active = profile.id == self.config.active_profile_id;
            let item = button(
                column![
                    text(&profile.name).size(13),
                    text(&profile.description).size(11).color(t.muted),
                    text(format!("{} reglas", profile.rules.len()))
                        .size(10)
                        .color(if is_active { t.accent } else { t.emerald }),
                ]
                .spacing(4),
            )
            .width(Length::Fill)
            .padding(10)
            .style(theme::selectable_item(mode, is_active))
            .on_press(Message::SelectProfile(profile.id.clone()));
            list = list.push(item);
        }

        container(
            column![
                text("1. ELIGE UN PERFIL").size(11).color(t.muted),
                horizontal_rule(1),
                scrollable(list).height(Length::Fill),
            ]
            .spacing(10),
        )
        .padding(12)
        .width(Length::Fixed(275.0))
        .height(Length::Fill)
        .style(theme::panel_container(mode))
        .into()
    }

    fn view_simple_workspace(&self) -> Element<'_, Message> {
        let mode = self.theme_mode;
        let t = mode.tokens();
        let active = self.active_profile();

        let Some(plan) = &self.plan else {
            // Estado vacío limpio con mascota y UNA sola acción clara (baseline-ui)
            let mut pick_btn = button(text("Seleccionar carpeta para organizar").size(14))
                .padding([12, 22])
                .style(theme::primary_button(mode));
            if !self.busy {
                pick_btn = pick_btn.on_press(Message::PickFolderRequested);
            }

            let empty = column![
                image(self.mascot.clone())
                    .width(Length::Fixed(108.0))
                    .height(Length::Fixed(108.0)),
                text(format!("Perfil activo: {}", active.name))
                    .size(18)
                    .color(t.text),
                text("Primero verás exactamente qué carpetas se crearán (Dry-Run) sin tocar ningún archivo.")
                    .size(13)
                    .color(t.muted),
                pick_btn,
            ]
            .spacing(14)
            .align_x(Alignment::Center);

            return container(empty)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .padding(24)
                .style(theme::panel_container(mode))
                .into();
        };

        // Agrupar por carpeta raíz destino para una vista visual súper clara
        let mut folder_groups: BTreeMap<String, (FolderIconKind, usize, usize)> = BTreeMap::new();
        for op in &plan.operations {
            if op.action == PlannedAction::Skip {
                continue;
            }
            let top_folder = if op.action == PlannedAction::ProtectedProject {
                "Proyectos Protegidos (intactos)".to_string()
            } else {
                op.destination
                    .strip_prefix(&plan.root_dir)
                    .ok()
                    .and_then(|rel| rel.components().next())
                    .map(|c| c.as_os_str().to_string_lossy().to_string())
                    .unwrap_or_else(|| op.category.clone())
            };
            let icon = FolderIconKind::from_category(&op.category);
            let entry = folder_groups.entry(top_folder).or_insert((icon, 0, 0));
            if op.action == PlannedAction::Move {
                entry.1 += 1;
            } else if op.action == PlannedAction::ProtectedProject {
                entry.2 += 1;
            }
        }

        let mut cards = Column::new().spacing(8);
        for (folder_name, (icon, moves, protected)) in folder_groups {
            let count_text = if protected > 0 {
                format!("{protected} protegidos")
            } else {
                format!("{moves} archivos")
            };
            let badge_color = if protected > 0 { t.amber } else { t.emerald };

            cards = cards.push(
                container(
                    row![
                        container(text(icon.ui_badge()).size(11).color(badge_color))
                            .padding([4, 8])
                            .style(theme::badge_container(badge_color)),
                        text(folder_name).size(14).color(t.text),
                        Space::with_width(Length::Fill),
                        text(count_text).size(12).color(t.muted),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .padding([10, 14])
                .width(Length::Fill)
                .style(theme::elevated_card(mode)),
            );
        }

        let mut pick_btn = button(text("Cambiar carpeta").size(12))
            .padding([8, 12])
            .style(theme::secondary_button(mode));
        if !self.busy {
            pick_btn = pick_btn.on_press(Message::PickFolderRequested);
        }

        let studio_btn = button(text("Personalizar en Studio").size(12))
            .padding([8, 12])
            .style(theme::secondary_button(mode))
            .on_press(Message::SwitchLayer(AppLayer::Studio));

        let mut apply_btn =
            button(text(format!("Organizar {} archivos", plan.movable_count())).size(13))
                .padding([8, 18])
                .style(theme::primary_button(mode));
        if !self.busy && plan.movable_count() > 0 {
            apply_btn = apply_btn.on_press(Message::ExecutePlanRequested);
        }

        let folder_str = self
            .selected_folder
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default();

        container(
            column![
                row![
                    column![
                        text("2. VISTA PREVIA DE TUS CARPETAS")
                            .size(11)
                            .color(t.muted),
                        text(folder_str).size(13).color(t.accent),
                    ]
                    .spacing(2),
                    Space::with_width(Length::Fill),
                    pick_btn,
                    studio_btn,
                    apply_btn,
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                container(text(&self.status_message).size(12).color(t.muted))
                    .padding([8, 12])
                    .width(Length::Fill)
                    .style(theme::elevated_card(mode)),
                horizontal_rule(1),
                scrollable(cards).height(Length::Fill),
            ]
            .spacing(10),
        )
        .padding(14)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::panel_container(mode))
        .into()
    }

    // ==================== CAPA STUDIO (PERSONALIZADO) ====================

    fn view_studio_sidebar(&self) -> Element<'_, Message> {
        let mode = self.theme_mode;
        let t = mode.tokens();

        let tabs = row![
            button(text("Perfiles").size(12))
                .width(Length::Fill)
                .padding([6, 8])
                .style(theme::selectable_item(
                    mode,
                    self.studio_tab == StudioTab::Profiles
                ))
                .on_press(Message::SwitchStudioTab(StudioTab::Profiles)),
            button(text("Reglas").size(12))
                .width(Length::Fill)
                .padding([6, 8])
                .style(theme::selectable_item(
                    mode,
                    self.studio_tab == StudioTab::Rules
                ))
                .on_press(Message::SwitchStudioTab(StudioTab::Rules)),
        ]
        .spacing(6);

        let content: Element<'_, Message> = match self.studio_tab {
            StudioTab::Profiles => {
                let mut list = Column::new().spacing(8);
                for profile in &self.config.profiles {
                    let is_active = profile.id == self.config.active_profile_id;
                    let item = button(
                        column![
                            text(&profile.name).size(13),
                            text(&profile.description).size(10).color(t.muted),
                            text(format!("{} reglas", profile.rules.len()))
                                .size(10)
                                .color(if is_active { t.accent } else { t.emerald }),
                        ]
                        .spacing(3),
                    )
                    .width(Length::Fill)
                    .padding(9)
                    .style(theme::selectable_item(mode, is_active))
                    .on_press(Message::SelectProfile(profile.id.clone()));
                    list = list.push(item);
                }

                let depth_controls = column![
                    horizontal_rule(1),
                    text("DISEÑO DE CARPETAS (1 CLIC)").size(10).color(t.muted),
                    row![
                        button(text("Plano").size(11))
                            .width(Length::Fill)
                            .padding([5, 6])
                            .style(theme::secondary_button(mode))
                            .on_press(Message::ApplyDepthPreset(FolderDepthPreset::Flat)),
                        button(text("Por año").size(11))
                            .width(Length::Fill)
                            .padding([5, 6])
                            .style(theme::secondary_button(mode))
                            .on_press(Message::ApplyDepthPreset(FolderDepthPreset::ByYear)),
                    ]
                    .spacing(6),
                    row![
                        button(text("Año/Mes").size(11))
                            .width(Length::Fill)
                            .padding([5, 6])
                            .style(theme::secondary_button(mode))
                            .on_press(Message::ApplyDepthPreset(FolderDepthPreset::ByYearMonth)),
                        button(text("Autor/Año").size(11))
                            .width(Length::Fill)
                            .padding([5, 6])
                            .style(theme::secondary_button(mode))
                            .on_press(Message::ApplyDepthPreset(FolderDepthPreset::ByAuthorYear)),
                    ]
                    .spacing(6),
                    button(text("+ Clonar perfil activo").size(11))
                        .width(Length::Fill)
                        .padding([6, 8])
                        .style(theme::secondary_button(mode))
                        .on_press(Message::CloneActiveProfileRequested),
                ]
                .spacing(6);

                column![scrollable(list).height(Length::Fill), depth_controls]
                    .spacing(8)
                    .into()
            }
            StudioTab::Rules => {
                let active = self.active_profile();
                let form = column![
                    text(format!("Reglas en '{}'", active.name))
                        .size(12)
                        .color(t.accent),
                    text("Extensión (ej. .mnota, .fits)")
                        .size(10)
                        .color(t.muted),
                    text_input(".mnota", &self.new_rule_ext)
                        .on_input(Message::RuleExtChanged)
                        .style(theme::hud_input(mode))
                        .size(12),
                    text("Carpeta / Categoría").size(10).color(t.muted),
                    text_input("Notas_Custom", &self.new_rule_category)
                        .on_input(Message::RuleCategoryChanged)
                        .style(theme::hud_input(mode))
                        .size(12),
                    text("Extractor").size(10).color(t.muted),
                    pick_list(
                        &ExtractorChoice::ALL[..],
                        Some(self.new_rule_extractor),
                        Message::RuleExtractorChanged,
                    )
                    .width(Length::Fill)
                    .text_size(12),
                    text("Plantilla destino").size(10).color(t.muted),
                    text_input(
                        "{categoria}/{anio}/{nombre_original}.{ext}",
                        &self.new_rule_template,
                    )
                    .on_input(Message::RuleTemplateChanged)
                    .style(theme::hud_input(mode))
                    .size(12),
                    text("Regex opcional").size(10).color(t.muted),
                    text_input(
                        r"^(?P<autor>[^-]+)-(?P<anio>\d{4})-(?P<titulo>.+)$",
                        &self.new_rule_regex,
                    )
                    .on_input(Message::RuleRegexChanged)
                    .style(theme::hud_input(mode))
                    .size(12),
                    button(text("+ Añadir / Actualizar Regla").size(12))
                        .width(Length::Fill)
                        .padding([7, 10])
                        .style(theme::primary_button(mode))
                        .on_press(Message::AddCustomRuleRequested),
                    horizontal_rule(1),
                    text(format!("Config: {}", self.config_repo.path().display()))
                        .size(10)
                        .color(t.muted),
                ]
                .spacing(5);

                let mut existing = Column::new().spacing(4);
                for r in &active.rules {
                    let rule_id = r.id.clone();
                    existing = existing.push(
                        container(
                            row![
                                column![
                                    text(format!("{} → {}", r.extensions.join(", "), r.category))
                                        .size(11)
                                        .color(t.text),
                                    text(r.destination_template.clone()).size(10).color(t.muted),
                                ]
                                .spacing(2)
                                .width(Length::Fill),
                                button(text("×").size(12))
                                    .padding([2, 7])
                                    .style(theme::danger_button(mode))
                                    .on_press(Message::DeleteRuleRequested(rule_id)),
                            ]
                            .spacing(6)
                            .align_y(Alignment::Center),
                        )
                        .padding(6)
                        .width(Length::Fill)
                        .style(theme::elevated_card(mode)),
                    );
                }

                scrollable(column![form, existing].spacing(8))
                    .height(Length::Fill)
                    .into()
            }
        };

        container(
            column![
                text("STUDIO // PERFILES Y REGLAS").size(11).color(t.muted),
                tabs,
                horizontal_rule(1),
                content,
            ]
            .spacing(8),
        )
        .padding(10)
        .width(Length::Fixed(265.0))
        .height(Length::Fill)
        .style(theme::panel_container(mode))
        .into()
    }

    fn view_studio_diff(&self) -> Element<'_, Message> {
        let mode = self.theme_mode;
        let t = mode.tokens();

        let folder_label = self
            .selected_folder
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Ninguna carpeta seleccionada".to_string());

        let mut pick_btn = button(text("Seleccionar carpeta").size(12))
            .padding([7, 12])
            .style(theme::primary_button(mode));
        if !self.busy {
            pick_btn = pick_btn.on_press(Message::PickFolderRequested);
        }

        let mut rescan_btn = button(text("Re-escanear").size(12))
            .padding([7, 10])
            .style(theme::secondary_button(mode));
        if !self.busy && self.selected_folder.is_some() {
            rescan_btn = rescan_btn.on_press(Message::RescanRequested);
        }

        let can_apply = !self.busy && self.plan.as_ref().is_some_and(|p| p.movable_count() > 0);
        let mut apply_btn = button(text("Aplicar cambios").size(12))
            .padding([7, 14])
            .style(theme::primary_button(mode));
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
                text(folder_label).size(12).color(t.accent),
                text(&self.status_message).size(11).color(t.muted),
            ]
            .spacing(3),
        )
        .padding([8, 10])
        .width(Length::Fill)
        .style(theme::elevated_card(mode));

        let metrics: Element<'_, Message> = if let Some(plan) = &self.plan {
            let filter_bar = row![
                text_input(
                    "Filtrar por archivo, categoría o destino...",
                    &self.diff_search
                )
                .on_input(Message::DiffSearchChanged)
                .style(theme::hud_input(mode))
                .size(12)
                .width(Length::Fill),
                filter_button(mode, "Todos", DiffFilter::All, self.diff_filter),
                filter_button(mode, "Mover", DiffFilter::Move, self.diff_filter),
                filter_button(mode, "Proy.", DiffFilter::Protected, self.diff_filter),
                filter_button(mode, "Colis.", DiffFilter::Collision, self.diff_filter),
                filter_button(mode, "Skip", DiffFilter::Skip, self.diff_filter),
            ]
            .spacing(6)
            .align_y(Alignment::Center);

            column![
                row![
                    metric_pill("TOTAL", plan.total_count(), t.text, t.muted),
                    metric_pill("A MOVER", plan.movable_count(), t.emerald, t.muted),
                    metric_pill("PROYECTOS", plan.protected_count(), t.amber, t.muted),
                    metric_pill("COLISIONES", plan.collision_count(), t.red, t.muted),
                    metric_pill("OMITIDOS", plan.skipped_count(), t.muted, t.muted),
                ]
                .spacing(6),
                filter_bar,
            ]
            .spacing(8)
            .into()
        } else {
            Space::with_height(Length::Shrink).into()
        };

        let table_header = row![
            text("ARCHIVO")
                .size(10)
                .color(t.muted)
                .width(Length::FillPortion(3)),
            text("CARPETA / META")
                .size(10)
                .color(t.muted)
                .width(Length::FillPortion(2)),
            text("RUTA DESTINO (DRY-RUN)")
                .size(10)
                .color(t.muted)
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
                    PlannedAction::Move => ("MOVE", t.emerald),
                    PlannedAction::ProtectedProject => ("PROYECTO", t.amber),
                    PlannedAction::Collision => ("COLISIÓN", t.red),
                    PlannedAction::Skip => ("SKIP", t.muted),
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
                            text(src_name).size(12).color(t.text),
                            container(text(tag).size(9).color(color))
                                .padding([1, 6])
                                .style(theme::badge_container(color)),
                        ]
                        .spacing(3)
                        .width(Length::FillPortion(3)),
                        text(meta_summary)
                            .size(11)
                            .color(t.muted)
                            .width(Length::FillPortion(2)),
                        text(rel_dest)
                            .size(11)
                            .color(if op.action == PlannedAction::Collision {
                                t.red
                            } else {
                                t.accent
                            })
                            .width(Length::FillPortion(4)),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .padding([7, 10])
                .width(Length::Fill)
                .style(theme::selectable_item(mode, is_selected))
                .on_press(Message::SelectOperation(op.id));

                list = list.push(row_btn);
            }
            scrollable(list).height(Length::Fill).into()
        } else {
            container(
                column![
                    image(self.mascot.clone())
                        .width(Length::Fixed(72.0))
                        .height(Length::Fixed(72.0)),
                    text("Selecciona una carpeta para ver el Diff en vivo sin modificar archivos.")
                        .size(13)
                        .color(t.muted),
                ]
                .spacing(10)
                .align_x(Alignment::Center),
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
            .spacing(8),
        )
        .padding(10)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::panel_container(mode))
        .into()
    }

    fn view_studio_inspector(&self) -> Element<'_, Message> {
        let mode = self.theme_mode;
        let t = mode.tokens();

        let selected_op = self.selected_op_id.and_then(|op_id| {
            self.plan
                .as_ref()
                .and_then(|plan| plan.operations.iter().find(|o| o.id == op_id))
        });

        let inspector_section: Element<'_, Message> = if let Some(op) = selected_op {
            let mut details = Column::new().spacing(5);
            let name = op
                .source
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("?");
            details = details.push(text(name).size(13).color(t.accent));

            if let Some(pages) = op.metadata.page_count {
                details = details.push(
                    text(format!(
                        "Páginas: {pages} · Orientación: {:?}",
                        op.metadata.orientation
                    ))
                    .size(11)
                    .color(t.muted),
                );
            }
            if let Some(reason) = &op.reason {
                details = details.push(text(reason).size(11).color(t.amber));
            }

            let editor = column![
                text("Autor").size(10).color(t.muted),
                text_input("Desconocido", &self.inspector_author)
                    .on_input(Message::InspectorAuthorChanged)
                    .style(theme::hud_input(mode))
                    .size(12),
                text("Título").size(10).color(t.muted),
                text_input("Título del documento", &self.inspector_title)
                    .on_input(Message::InspectorTitleChanged)
                    .style(theme::hud_input(mode))
                    .size(12),
                text("Categoría / Carpeta").size(10).color(t.muted),
                text_input("Categoría destino", &self.inspector_category)
                    .on_input(Message::InspectorCategoryChanged)
                    .style(theme::hud_input(mode))
                    .size(12),
                text("Año").size(10).color(t.muted),
                text_input("2026", &self.inspector_year)
                    .on_input(Message::InspectorYearChanged)
                    .style(theme::hud_input(mode))
                    .size(12),
                button(text("Recalcular destino en vivo").size(12))
                    .width(Length::Fill)
                    .padding([7, 10])
                    .style(theme::primary_button(mode))
                    .on_press(Message::ApplyInspectorChanges),
            ]
            .spacing(5);

            column![details, horizontal_rule(1), editor]
                .spacing(8)
                .into()
        } else {
            text("Selecciona un archivo del Diff para editar Autor, Título o Categoría antes de moverlo.")
                .size(12)
                .color(t.muted)
                .into()
        };

        let mut history_list = Column::new().spacing(6);
        for batch in self.batches.iter().take(5) {
            let short_id = &batch.id.to_string()[..8];
            let ts = batch.timestamp.format("%Y-%m-%d %H:%M").to_string();
            let status_row: Element<'_, Message> = if batch.rolled_back {
                text("REVERTIDO").size(10).color(t.muted).into()
            } else {
                let mut btn = button(text("Deshacer").size(11))
                    .padding([4, 8])
                    .style(theme::danger_button(mode));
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
                                .color(t.text),
                            text(format!("{ts} · {}", batch.profile_id))
                                .size(10)
                                .color(t.muted),
                        ]
                        .spacing(2),
                        Space::with_width(Length::Fill),
                        status_row,
                    ]
                    .align_y(Alignment::Center),
                )
                .padding(8)
                .width(Length::Fill)
                .style(theme::elevated_card(mode)),
            );
        }

        container(
            column![
                text("INSPECTOR DE METADATOS").size(11).color(t.muted),
                horizontal_rule(1),
                inspector_section,
                Space::with_height(Length::Fixed(8.0)),
                horizontal_rule(1),
                text("HISTORIAL SQLITE (ROLLBACK)").size(11).color(t.muted),
                scrollable(history_list).height(Length::Fill),
            ]
            .spacing(8),
        )
        .padding(10)
        .width(Length::Fixed(285.0))
        .height(Length::Fill)
        .style(theme::panel_container(mode))
        .into()
    }
}

fn filter_button(
    mode: ThemeMode,
    label: &str,
    target: DiffFilter,
    current: DiffFilter,
) -> Element<'_, Message> {
    button(text(label).size(11))
        .padding([5, 8])
        .style(theme::selectable_item(mode, current == target))
        .on_press(Message::DiffFilterChanged(target))
        .into()
}

fn metric_pill(
    label: &str,
    count: usize,
    color: iced::Color,
    muted: iced::Color,
) -> Element<'_, Message> {
    container(
        Row::new()
            .push(text(label).size(10).color(muted))
            .push(text(count.to_string()).size(12).color(color))
            .spacing(6)
            .align_y(Alignment::Center),
    )
    .padding([4, 9])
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
