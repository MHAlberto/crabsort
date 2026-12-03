#![allow(clippy::literal_string_with_formatting_args)]

use crate::icon;
use crate::theme::{self, ThemeMode};
use crapsort_application::{ExecutePlanUseCase, PlanOptions, PlanUseCase, RollbackUseCase};
use crapsort_domain::{
    BatchRecord, ConfigRepository, ExtensionRule, ExtractorKind, FolderDepthPreset,
    HistoryRepository, OrganizationPlan, PlannedAction, Profile, ReleaseInfo, RulesConfig,
    UpdateChecker, default_config,
};
use crapsort_infrastructure::{
    CachedMetadataExtractor, CompositeMetadataExtractor, GitHubUpdateChecker, LocalFileScanner,
    LocalFileSystem, SqliteHistoryRepository, TomlConfigRepository, UserPreferences,
};
use iced::widget::{
    Column, Space, button, column, container, horizontal_rule, image, mouse_area, pick_list, row,
    scrollable, text, text_input,
};
use iced::{Alignment, Element, Length, Task, Theme, window};
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppView {
    Organize,
    Customize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomizeTab {
    Structure,
    Rules,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffFilter {
    All,
    Move,
    Protected,
    Collision,
}

impl DiffFilter {
    fn matches(self, action: PlannedAction) -> bool {
        match self {
            Self::All => true,
            Self::Move => action == PlannedAction::Move,
            Self::Protected => action == PlannedAction::ProtectedProject,
            Self::Collision => action == PlannedAction::Collision,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtractorChoice {
    PdfMeta,
    EpubMeta,
    OfficeXml,
    FilenameRegex,
    None,
}

impl ExtractorChoice {
    const ALL: [Self; 5] = [
        Self::PdfMeta,
        Self::EpubMeta,
        Self::OfficeXml,
        Self::FilenameRegex,
        Self::None,
    ];

    fn to_kind(self) -> ExtractorKind {
        match self {
            Self::PdfMeta => ExtractorKind::PdfMeta,
            Self::EpubMeta => ExtractorKind::EpubMeta,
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
            Self::EpubMeta => f.write_str("epub_meta"),
            Self::OfficeXml => f.write_str("office_xml"),
            Self::FilenameRegex => f.write_str("filename_regex"),
            Self::None => f.write_str("none"),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    // Controles de ventana integrados en la barra superior
    DragWindow,
    MinimizeWindow,
    ToggleMaximizeWindow,
    CloseWindow,

    // Navegación y tema
    SwitchView(AppView),
    SwitchCustomizeTab(CustomizeTab),
    ToggleTheme,

    // Perfiles y estructura de carpetas
    SelectProfile(String),
    CloneActiveProfileRequested,
    ApplyDepthPreset(FolderDepthPreset),

    // Carpeta, opciones y Dry-Run
    PickFolderRequested,
    FolderPicked(Option<PathBuf>),
    RescanRequested,
    ToggleRecursive,
    ToggleCleanFilenames,
    ToggleDetectDuplicates,
    ToggleFolderCard(String),
    ExcludeOperation(Uuid),
    PlanComputed(Result<OrganizationPlan, String>),

    // Ejecución y Rollback
    ExecutePlanRequested,
    PlanExecuted(Result<BatchRecord, String>),
    RollbackBatchRequested(Uuid),
    BatchRolledBack(Result<BatchRecord, String>),
    HistoryLoaded(Result<Vec<BatchRecord>, String>),

    // Inspector (Personalizar -> derecha)
    SelectOperation(Uuid),
    InspectorAuthorChanged(String),
    InspectorTitleChanged(String),
    InspectorCategoryChanged(String),
    InspectorYearChanged(String),
    ApplyInspectorChanges,

    // Editor de reglas personalizadas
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
    CheckUpdatesRequested,
    UpdateChecked {
        result: Result<Option<ReleaseInfo>, String>,
        manual: bool,
    },
    InstallUpdateRequested,
    UpdateInstallFinished(Result<PathBuf, String>),
}

pub struct CrapSortApp {
    config_repo: TomlConfigRepository,
    prefs_path: PathBuf,
    history_path: PathBuf,
    config: RulesConfig,
    mascot: image::Handle,

    current_view: AppView,
    customize_tab: CustomizeTab,
    theme_mode: ThemeMode,

    selected_folder: Option<PathBuf>,
    plan_options: PlanOptions,
    expanded_folders: HashSet<String>,
    plan: Option<OrganizationPlan>,
    selected_op_id: Option<Uuid>,
    batches: Vec<BatchRecord>,

    // Inspector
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

    // Filtros del Diff
    diff_search: String,
    diff_filter: DiffFilter,

    // Estado
    busy: bool,
    checking_updates: bool,
    updating: bool,
    status_message: String,
    available_update: Option<ReleaseInfo>,
}

impl CrapSortApp {
    pub fn new() -> (Self, Task<Message>) {
        let config_repo = TomlConfigRepository::new(TomlConfigRepository::default_config_path());
        let prefs_path = TomlConfigRepository::default_preferences_path();
        let history_path = TomlConfigRepository::default_history_path();
        let config = config_repo
            .load_config()
            .unwrap_or_else(|_| default_config());
        let prefs = UserPreferences::load(&prefs_path);

        let initial_folder = prefs.last_folder.filter(|p| p.is_dir());
        let theme_mode = if prefs.dark_mode {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        let plan_options = PlanOptions {
            recursive: prefs.recursive,
            clean_filenames: prefs.clean_filenames,
            detect_duplicates: prefs.detect_duplicates,
        };

        let mut app = Self {
            config_repo,
            prefs_path,
            history_path: history_path.clone(),
            config,
            mascot: icon::mascot_handle(),
            current_view: AppView::Organize,
            customize_tab: CustomizeTab::Structure,
            theme_mode,
            selected_folder: initial_folder,
            plan_options,
            expanded_folders: HashSet::new(),
            plan: None,
            selected_op_id: None,
            batches: Vec::new(),
            inspector_author: String::new(),
            inspector_title: String::new(),
            inspector_category: String::new(),
            inspector_year: String::new(),
            new_rule_ext: ".mnota".to_string(),
            new_rule_category: "Notas".to_string(),
            new_rule_template: "{categoria}/{nombre_original}.{ext}".to_string(),
            new_rule_regex: String::new(),
            new_rule_extractor: ExtractorChoice::None,
            diff_search: String::new(),
            diff_filter: DiffFilter::All,
            busy: false,
            checking_updates: false,
            updating: false,
            status_message: "Selecciona una carpeta para ver cómo quedaría organizada.".to_string(),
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
                    .map_err(|e| e.to_string())
            },
            |result| Message::UpdateChecked {
                result,
                manual: false,
            },
        );

        let initial_scan_task = app.trigger_scan();

        (
            app,
            Task::batch([load_history_task, update_task, initial_scan_task]),
        )
    }

    fn save_preferences(&self) {
        let prefs = UserPreferences {
            dark_mode: self.theme_mode == ThemeMode::Dark,
            last_folder: self.selected_folder.clone(),
            recursive: self.plan_options.recursive,
            clean_filenames: self.plan_options.clean_filenames,
            detect_duplicates: self.plan_options.detect_duplicates,
        };
        let _ = prefs.save(&self.prefs_path);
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
        let options = self.plan_options;
        let cache_path = TomlConfigRepository::default_metadata_cache_path();
        self.busy = true;
        self.status_message = format!("Analizando '{}'...", folder.display());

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
                            .build_plan_with_options(&folder, &profile, options)
                            .map_err(|e| e.to_string())
                    }
                    Err(_) => {
                        let planner = PlanUseCase::new(
                            LocalFileScanner::new(),
                            CompositeMetadataExtractor::new(),
                            LocalFileSystem::new(),
                        );
                        planner
                            .build_plan_with_options(&folder, &profile, options)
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
            Message::DragWindow => window::get_latest().and_then(window::drag),
            Message::MinimizeWindow => {
                window::get_latest().and_then(|id| window::minimize(id, true))
            }
            Message::ToggleMaximizeWindow => window::get_latest().and_then(window::toggle_maximize),
            Message::CloseWindow => window::get_latest().and_then(window::close),

            Message::SwitchView(view) => {
                self.current_view = view;
                Task::none()
            }
            Message::SwitchCustomizeTab(tab) => {
                self.customize_tab = tab;
                Task::none()
            }
            Message::ToggleTheme => {
                self.theme_mode = match self.theme_mode {
                    ThemeMode::Dark => ThemeMode::Light,
                    ThemeMode::Light => ThemeMode::Dark,
                };
                self.save_preferences();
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
                let new_name = format!("{} (Personalizado)", active.name);
                let cloned = active.clone_as(new_id.clone(), new_name.clone());
                self.config.profiles.push(cloned);
                self.config.active_profile_id = new_id;
                let _ = self.config_repo.save_config(&self.config);
                self.status_message = format!("Perfil '{new_name}' creado.");
                self.trigger_scan()
            }
            Message::ApplyDepthPreset(preset) => {
                let active_id = self.config.active_profile_id.clone();
                if let Ok(profile) = self.config.profile_mut(&active_id) {
                    profile.apply_depth_preset(preset);
                    let _ = self.config_repo.save_config(&self.config);
                    self.status_message = format!("Estructura actualizada: {}", preset.template());
                    return self.trigger_scan();
                }
                Task::none()
            }
            Message::PickFolderRequested => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .set_title("Seleccionar carpeta para organizar")
                        .pick_folder()
                        .await
                        .map(|handle| handle.path().to_path_buf())
                },
                Message::FolderPicked,
            ),
            Message::FolderPicked(Some(path)) => {
                self.selected_folder = Some(path);
                self.selected_op_id = None;
                self.save_preferences();
                self.trigger_scan()
            }
            Message::FolderPicked(None) => Task::none(),
            Message::RescanRequested => self.trigger_scan(),
            Message::ToggleRecursive => {
                self.plan_options.recursive = !self.plan_options.recursive;
                self.save_preferences();
                self.trigger_scan()
            }
            Message::ToggleCleanFilenames => {
                self.plan_options.clean_filenames = !self.plan_options.clean_filenames;
                self.save_preferences();
                self.trigger_scan()
            }
            Message::ToggleDetectDuplicates => {
                self.plan_options.detect_duplicates = !self.plan_options.detect_duplicates;
                self.save_preferences();
                self.trigger_scan()
            }
            Message::ToggleFolderCard(folder) => {
                if !self.expanded_folders.remove(&folder) {
                    self.expanded_folders.insert(folder);
                }
                Task::none()
            }
            Message::ExcludeOperation(op_id) => {
                if let Some(plan) = self.plan.as_mut()
                    && let Some(op) = plan.operations.iter_mut().find(|o| o.id == op_id)
                {
                    op.action = PlannedAction::Skip;
                    op.reason = Some("Excluido manualmente".into());
                }
                Task::none()
            }
            Message::PlanComputed(result) => {
                self.busy = false;
                match result {
                    Ok(plan) => {
                        self.status_message = format!(
                            "{} archivos listos para organizar · {} proyectos protegidos · {} ms",
                            plan.movable_count(),
                            plan.protected_count(),
                            plan.metrics.total_duration_ms
                        );
                        self.selected_op_id = plan.operations.first().map(|op| op.id);
                        self.plan = Some(plan);
                        self.sync_inspector_from_selection();
                    }
                    Err(err) => {
                        self.status_message = format!("Error al analizar: {err}");
                    }
                }
                Task::none()
            }
            Message::ExecutePlanRequested => {
                let Some(plan) = self.plan.clone() else {
                    return Task::none();
                };
                if plan.movable_count() == 0 {
                    self.status_message = "No hay archivos pendientes por mover.".into();
                    return Task::none();
                }
                self.busy = true;
                self.status_message = "Organizando archivos...".into();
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
                            "¡Listo! {} archivos organizados. Puedes deshacer si lo necesitas.",
                            batch.moves.len()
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
                self.status_message = "Deshaciendo cambios...".into();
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
                            "Se restauraron {} archivos a su ubicación original.",
                            batch.moves.len()
                        );
                        if let Some(existing) = self.batches.iter_mut().find(|b| b.id == batch.id) {
                            existing.rolled_back = true;
                        }
                        self.trigger_scan()
                    }
                    Err(err) => {
                        self.status_message = format!("Error al deshacer: {err}");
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
                        self.status_message = "Destino actualizado en la vista previa.".to_string();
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
                    self.status_message = "Escribe al menos una extensión (ej. .mnota).".into();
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
                        self.status_message = "Regla guardada en reglas.toml.".into();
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
                    self.status_message = "Regla eliminada.".into();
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
            Message::CheckUpdatesRequested => {
                if self.checking_updates || self.updating {
                    return Task::none();
                }
                self.checking_updates = true;
                self.status_message = format!(
                    "Buscando actualizaciones en GitHub (actual v{})...",
                    env!("CARGO_PKG_VERSION")
                );
                Task::perform(
                    async move {
                        let checker = GitHubUpdateChecker::default();
                        checker
                            .check_for_update(env!("CARGO_PKG_VERSION"))
                            .map_err(|e| e.to_string())
                    },
                    |result| Message::UpdateChecked {
                        result,
                        manual: true,
                    },
                )
            }
            Message::UpdateChecked { result, manual } => {
                self.checking_updates = false;
                match result {
                    Ok(Some(rel)) => {
                        if manual || self.selected_folder.is_none() {
                            self.status_message = format!(
                                "Nueva versión v{} disponible. Haz clic en «Actualizar a v{}» para instalar.",
                                rel.version, rel.version
                            );
                        }
                        self.available_update = Some(rel);
                    }
                    Ok(None) => {
                        self.available_update = None;
                        if manual {
                            self.status_message = format!(
                                "Ya tienes la última versión (v{}).",
                                env!("CARGO_PKG_VERSION")
                            );
                        }
                    }
                    Err(err) => {
                        if manual {
                            self.status_message = format!("No se pudo consultar GitHub: {err}");
                        }
                    }
                }
                Task::none()
            }
            Message::InstallUpdateRequested => {
                let Some(rel) = self.available_update.clone() else {
                    return Task::none();
                };
                if self.updating {
                    return Task::none();
                }
                self.updating = true;
                self.status_message =
                    format!("Descargando y verificando SHA-256 de v{}...", rel.version);
                Task::perform(
                    async move {
                        GitHubUpdateChecker::download_and_install(&rel).map_err(|e| e.to_string())
                    },
                    Message::UpdateInstallFinished,
                )
            }
            Message::UpdateInstallFinished(result) => match result {
                Ok(_path) => {
                    #[cfg(windows)]
                    {
                        self.status_message =
                            "Instalador iniciado. Cerrando CrapSort para actualizar...".into();
                        window::get_latest().and_then(window::close)
                    }
                    #[cfg(not(windows))]
                    {
                        self.updating = false;
                        self.status_message =
                            format!("Paquete descargado y abierto: {}", _path.display());
                        Task::none()
                    }
                }
                Err(err) => {
                    self.updating = false;
                    self.status_message = format!("Error al actualizar: {err}");
                    Task::none()
                }
            },
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let mode = self.theme_mode;
        let titlebar = self.view_integrated_titlebar();

        let body: Element<'_, Message> = match self.current_view {
            AppView::Organize => row![self.view_organize_sidebar(), self.view_organize_main()]
                .spacing(12)
                .height(Length::Fill)
                .into(),
            AppView::Customize => row![
                self.view_customize_sidebar(),
                self.view_customize_diff(),
                self.view_customize_inspector(),
            ]
            .spacing(12)
            .height(Length::Fill)
            .into(),
        };

        let content = container(body)
            .padding(12)
            .width(Length::Fill)
            .height(Length::Fill);

        container(column![titlebar, content].spacing(0))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::root_container(mode))
            .into()
    }

    /// Barra superior integrada dentro de la ventana: logo + pestañas + zona arrastrable + controles nativos (minimizar, maximizar, cerrar).
    fn view_integrated_titlebar(&self) -> Element<'_, Message> {
        let mode = self.theme_mode;
        let t = mode.tokens();

        let brand = row![
            image(self.mascot.clone())
                .width(Length::Fixed(22.0))
                .height(Length::Fixed(22.0)),
            text("CrapSort")
                .size(14)
                .font(theme::UI_FONT_SEMIBOLD)
                .color(t.text),
            text(concat!("v", env!("CARGO_PKG_VERSION")))
                .size(11)
                .color(t.muted),
        ]
        .spacing(7)
        .align_y(Alignment::Center);

        let nav_tabs = row![
            button(text("Organizar").size(12))
                .padding([5, 12])
                .style(theme::selectable_item(
                    mode,
                    self.current_view == AppView::Organize
                ))
                .on_press(Message::SwitchView(AppView::Organize)),
            button(text("Personalizar").size(12))
                .padding([5, 12])
                .style(theme::selectable_item(
                    mode,
                    self.current_view == AppView::Customize
                ))
                .on_press(Message::SwitchView(AppView::Customize)),
        ]
        .spacing(4);

        let drag_spacer = mouse_area(
            container(Space::with_width(Length::Fill))
                .width(Length::Fill)
                .height(Length::Fixed(34.0)),
        )
        .on_press(Message::DragWindow);

        let update_btn: Element<'_, Message> = if self.updating {
            button(text("Actualizando...").size(11))
                .padding([5, 10])
                .style(theme::crab_button(mode))
                .into()
        } else if let Some(rel) = &self.available_update {
            button(text(format!("Actualizar a v{}", rel.version)).size(11))
                .padding([5, 10])
                .style(theme::crab_button(mode))
                .on_press(Message::InstallUpdateRequested)
                .into()
        } else {
            let label = if self.checking_updates {
                "Buscando..."
            } else {
                "Actualizar"
            };
            let mut btn = button(text(label).size(11))
                .padding([5, 10])
                .style(theme::secondary_button(mode));
            if !self.checking_updates {
                btn = btn.on_press(Message::CheckUpdatesRequested);
            }
            btn.into()
        };

        let undo_btn: Element<'_, Message> =
            if let Some(batch) = self.batches.iter().find(|b| !b.rolled_back) {
                let mut btn = button(text("Deshacer").size(11))
                    .padding([5, 10])
                    .style(theme::danger_button(mode));
                if !self.busy {
                    btn = btn.on_press(Message::RollbackBatchRequested(batch.id));
                }
                btn.into()
            } else {
                Space::with_width(Length::Shrink).into()
            };

        let theme_label = match mode {
            ThemeMode::Dark => "Claro",
            ThemeMode::Light => "Oscuro",
        };
        let theme_btn = button(text(theme_label).size(11))
            .padding([5, 10])
            .style(theme::secondary_button(mode))
            .on_press(Message::ToggleTheme);

        let win_btn = |glyph: &'static str, is_close: bool, msg: Message| {
            button(
                container(text(glyph).size(13))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            )
            .width(Length::Fixed(34.0))
            .height(Length::Fixed(28.0))
            .padding(0)
            .style(theme::window_control_button(mode, is_close))
            .on_press(msg)
        };

        let win_controls = row![
            win_btn("−", false, Message::MinimizeWindow),
            win_btn("□", false, Message::ToggleMaximizeWindow),
            win_btn("×", true, Message::CloseWindow),
        ]
        .spacing(2)
        .align_y(Alignment::Center);

        container(
            row![
                brand,
                Space::with_width(Length::Fixed(10.0)),
                nav_tabs,
                drag_spacer,
                update_btn,
                undo_btn,
                theme_btn,
                Space::with_width(Length::Fixed(6.0)),
                win_controls,
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([5, 10])
        .width(Length::Fill)
        .style(theme::titlebar_container(mode))
        .into()
    }

    // ==================== VISTA 1: ORGANIZAR ====================

    fn view_organize_sidebar(&self) -> Element<'_, Message> {
        let mode = self.theme_mode;
        let t = mode.tokens();

        let mut list = Column::new().spacing(6).padding([2, 0]);
        for profile in &self.config.profiles {
            let is_active = profile.id == self.config.active_profile_id;
            let item = button(
                column![
                    text(&profile.name).size(13).font(theme::UI_FONT_SEMIBOLD),
                    text(&profile.description).size(11).color(t.muted),
                ]
                .spacing(3),
            )
            .width(Length::Fill)
            .padding([10, 12])
            .style(theme::selectable_item(mode, is_active))
            .on_press(Message::SelectProfile(profile.id.clone()));
            list = list.push(item);
        }

        container(
            column![
                text("Perfiles")
                    .size(12)
                    .font(theme::UI_FONT_SEMIBOLD)
                    .color(t.muted),
                scrollable(list)
                    .direction(hidden_scrollbar())
                    .height(Length::Fill),
            ]
            .spacing(10),
        )
        .padding(14)
        .width(Length::Fixed(248.0))
        .height(Length::Fill)
        .style(theme::panel_container(mode))
        .into()
    }

    fn view_organize_main(&self) -> Element<'_, Message> {
        let mode = self.theme_mode;
        let t = mode.tokens();
        let active = self.active_profile();

        let Some(plan) = &self.plan else {
            let mut pick_btn = button(
                text("Seleccionar carpeta")
                    .size(13)
                    .font(theme::UI_FONT_SEMIBOLD),
            )
            .padding([10, 22])
            .style(theme::primary_button(mode));
            if !self.busy {
                pick_btn = pick_btn.on_press(Message::PickFolderRequested);
            }

            let empty = column![
                image(self.mascot.clone())
                    .width(Length::Fixed(92.0))
                    .height(Length::Fixed(92.0)),
                text(format!("Organizar con {}", active.name))
                    .size(21)
                    .font(theme::UI_FONT_SEMIBOLD)
                    .color(t.text),
                text("Verás exactamente qué carpetas se crearán antes de mover un solo archivo.")
                    .size(13)
                    .color(t.muted),
                Space::with_height(Length::Fixed(4.0)),
                pick_btn,
            ]
            .spacing(12)
            .align_x(Alignment::Center);

            return container(empty)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .padding(24)
                .style(theme::panel_container(mode))
                .into();
        };

        // Agrupar operaciones por ruta de carpeta destino para tarjetas desplegables
        let mut folder_groups: BTreeMap<String, Vec<&crapsort_domain::FileOperation>> =
            BTreeMap::new();
        for op in &plan.operations {
            if op.action == PlannedAction::Skip {
                continue;
            }
            let folder_label = if op.action == PlannedAction::ProtectedProject {
                "Proyectos protegidos".to_string()
            } else {
                op.destination
                    .parent()
                    .and_then(|p| p.strip_prefix(&plan.root_dir).ok())
                    .map(|rel| {
                        rel.components()
                            .map(|c| c.as_os_str().to_string_lossy().to_string())
                            .collect::<Vec<_>>()
                            .join(" / ")
                    })
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| op.category.clone())
            };
            folder_groups.entry(folder_label).or_default().push(op);
        }

        let mut cards = Column::new().spacing(8);
        if folder_groups.is_empty() {
            cards = cards.push(
                container(
                    text("No hay archivos pendientes por organizar en esta carpeta.")
                        .size(13)
                        .color(t.muted),
                )
                .padding(24)
                .center_x(Length::Fill),
            );
        } else {
            for (folder_name, ops) in folder_groups {
                let protected = ops
                    .iter()
                    .filter(|o| o.action == PlannedAction::ProtectedProject)
                    .count();
                let moves = ops
                    .iter()
                    .filter(|o| o.action == PlannedAction::Move)
                    .count();
                let is_expanded = self.expanded_folders.contains(&folder_name);

                let (label, accent) = if protected > 0 {
                    (format!("{protected} protegidos"), t.amber)
                } else if folder_name == "Duplicados" {
                    (format!("{moves} duplicados"), t.amber)
                } else if moves == 1 {
                    ("1 archivo".to_string(), t.emerald)
                } else {
                    (format!("{moves} archivos"), t.emerald)
                };

                let chevron = if is_expanded { "▾" } else { "▸" };
                let header_btn = button(
                    row![
                        text(chevron).size(12).color(t.muted),
                        text(folder_name.clone()).size(14).color(t.text),
                        Space::with_width(Length::Fill),
                        container(text(label).size(11).color(accent))
                            .padding([3, 10])
                            .style(theme::badge_container(accent)),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .padding([10, 14])
                .width(Length::Fill)
                .style(theme::selectable_item(mode, is_expanded))
                .on_press(Message::ToggleFolderCard(folder_name.clone()));

                let mut card_col = Column::new().push(header_btn).spacing(6);

                if is_expanded {
                    let mut file_rows = Column::new().spacing(4);
                    for op in ops {
                        let src_name = op
                            .source
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("?");
                        let dst_name = op
                            .destination
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or(src_name);

                        let display = if src_name != dst_name {
                            format!("{src_name}  →  {dst_name}")
                        } else {
                            src_name.to_string()
                        };

                        let exclude_btn: Element<'_, Message> = if op.action == PlannedAction::Move
                        {
                            button(text("×").size(11))
                                .padding([2, 7])
                                .style(theme::secondary_button(mode))
                                .on_press(Message::ExcludeOperation(op.id))
                                .into()
                        } else {
                            Space::with_width(Length::Shrink).into()
                        };

                        file_rows = file_rows.push(
                            row![
                                text(display).size(12).color(t.muted).width(Length::Fill),
                                exclude_btn,
                            ]
                            .spacing(8)
                            .align_y(Alignment::Center)
                            .padding([3, 10]),
                        );
                    }
                    card_col = card_col.push(horizontal_rule(1)).push(file_rows);
                }

                cards = cards.push(
                    container(card_col)
                        .padding(4)
                        .width(Length::Fill)
                        .style(theme::elevated_card(mode)),
                );
            }
        }

        let options_strip = row![
            button(
                text(if self.plan_options.recursive {
                    "Alcance: Subcarpetas"
                } else {
                    "Alcance: Solo sueltos"
                })
                .size(11),
            )
            .padding([5, 10])
            .style(theme::selectable_item(mode, self.plan_options.recursive))
            .on_press(Message::ToggleRecursive),
            button(text("Limpiar nombres").size(11))
                .padding([5, 10])
                .style(theme::selectable_item(
                    mode,
                    self.plan_options.clean_filenames
                ))
                .on_press(Message::ToggleCleanFilenames),
            button(text("Duplicados BLAKE3").size(11))
                .padding([5, 10])
                .style(theme::selectable_item(
                    mode,
                    self.plan_options.detect_duplicates
                ))
                .on_press(Message::ToggleDetectDuplicates),
            Space::with_width(Length::Fill),
            text(&self.status_message).size(11).color(t.muted),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let mut pick_btn = button(text("Cambiar carpeta").size(12))
            .padding([8, 14])
            .style(theme::secondary_button(mode));
        if !self.busy {
            pick_btn = pick_btn.on_press(Message::PickFolderRequested);
        }

        let customize_btn = button(text("Ver detalle").size(12))
            .padding([8, 14])
            .style(theme::secondary_button(mode))
            .on_press(Message::SwitchView(AppView::Customize));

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
                        text(format!("Vista previa — {}", active.name))
                            .size(15)
                            .color(t.text),
                        text(folder_str).size(12).color(t.muted),
                    ]
                    .spacing(2),
                    Space::with_width(Length::Fill),
                    pick_btn,
                    customize_btn,
                    apply_btn,
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                options_strip,
                scrollable(cards)
                    .direction(hidden_scrollbar())
                    .height(Length::Fill),
            ]
            .spacing(10),
        )
        .padding(16)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::panel_container(mode))
        .into()
    }

    // ==================== VISTA 2: PERSONALIZAR ====================

    fn view_customize_sidebar(&self) -> Element<'_, Message> {
        let mode = self.theme_mode;
        let t = mode.tokens();

        let tabs = row![
            button(text("Estructura").size(12))
                .width(Length::Fill)
                .padding([6, 8])
                .style(theme::selectable_item(
                    mode,
                    self.customize_tab == CustomizeTab::Structure
                ))
                .on_press(Message::SwitchCustomizeTab(CustomizeTab::Structure)),
            button(text("Reglas").size(12))
                .width(Length::Fill)
                .padding([6, 8])
                .style(theme::selectable_item(
                    mode,
                    self.customize_tab == CustomizeTab::Rules
                ))
                .on_press(Message::SwitchCustomizeTab(CustomizeTab::Rules)),
        ]
        .spacing(6);

        let content: Element<'_, Message> = match self.customize_tab {
            CustomizeTab::Structure => {
                let mut list = Column::new().spacing(6);
                for profile in &self.config.profiles {
                    let is_active = profile.id == self.config.active_profile_id;
                    let item = button(text(&profile.name).size(13))
                        .width(Length::Fill)
                        .padding([8, 10])
                        .style(theme::selectable_item(mode, is_active))
                        .on_press(Message::SelectProfile(profile.id.clone()));
                    list = list.push(item);
                }

                let depth_controls = column![
                    text("Estructura de carpetas")
                        .size(12)
                        .font(theme::UI_FONT_SEMIBOLD)
                        .color(t.muted),
                    row![
                        button(text("Por tema").size(11))
                            .width(Length::Fill)
                            .padding([6, 8])
                            .style(theme::secondary_button(mode))
                            .on_press(Message::ApplyDepthPreset(FolderDepthPreset::ByTopic)),
                        button(text("1 nivel").size(11))
                            .width(Length::Fill)
                            .padding([6, 8])
                            .style(theme::secondary_button(mode))
                            .on_press(Message::ApplyDepthPreset(FolderDepthPreset::Flat)),
                    ]
                    .spacing(6),
                    button(text("Por autor").size(11))
                        .width(Length::Fill)
                        .padding([6, 8])
                        .style(theme::secondary_button(mode))
                        .on_press(Message::ApplyDepthPreset(FolderDepthPreset::ByAuthor)),
                    button(text("+ Clonar perfil").size(12))
                        .width(Length::Fill)
                        .padding([7, 10])
                        .style(theme::secondary_button(mode))
                        .on_press(Message::CloneActiveProfileRequested),
                ]
                .spacing(8);

                column![
                    scrollable(list)
                        .direction(hidden_scrollbar())
                        .height(Length::Fill),
                    depth_controls
                ]
                .spacing(12)
                .into()
            }
            CustomizeTab::Rules => {
                let active = self.active_profile();
                let form = column![
                    text("Extensión (ej. .mnota)").size(11).color(t.muted),
                    text_input(".mnota", &self.new_rule_ext)
                        .on_input(Message::RuleExtChanged)
                        .style(theme::hud_input(mode))
                        .size(12),
                    text("Carpeta destino").size(11).color(t.muted),
                    text_input("Notas", &self.new_rule_category)
                        .on_input(Message::RuleCategoryChanged)
                        .style(theme::hud_input(mode))
                        .size(12),
                    text("Extractor").size(11).color(t.muted),
                    pick_list(
                        &ExtractorChoice::ALL[..],
                        Some(self.new_rule_extractor),
                        Message::RuleExtractorChanged,
                    )
                    .width(Length::Fill)
                    .text_size(12),
                    text("Plantilla").size(11).color(t.muted),
                    text_input(
                        "{categoria}/{nombre_original}.{ext}",
                        &self.new_rule_template,
                    )
                    .on_input(Message::RuleTemplateChanged)
                    .style(theme::hud_input(mode))
                    .size(12),
                    text("Regex opcional").size(11).color(t.muted),
                    text_input(
                        r"^(?P<autor>[^-]+)-(?P<anio>\d{4})-(?P<titulo>.+)$",
                        &self.new_rule_regex,
                    )
                    .on_input(Message::RuleRegexChanged)
                    .style(theme::hud_input(mode))
                    .size(12),
                    button(text("+ Guardar regla").size(12))
                        .width(Length::Fill)
                        .padding([8, 10])
                        .style(theme::primary_button(mode))
                        .on_press(Message::AddCustomRuleRequested),
                    horizontal_rule(1),
                ]
                .spacing(6);

                let mut existing = Column::new().spacing(6);
                for r in &active.rules {
                    let rule_id = r.id.clone();
                    existing = existing.push(
                        container(
                            row![
                                column![
                                    text(r.category.clone()).size(12).color(t.text),
                                    text(r.extensions.join(", ")).size(10).color(t.muted),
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
                        .padding([6, 8])
                        .width(Length::Fill)
                        .style(theme::elevated_card(mode)),
                    );
                }

                scrollable(column![form, existing].spacing(8))
                    .height(Length::Fill)
                    .into()
            }
        };

        container(column![tabs, horizontal_rule(1), content].spacing(10))
            .padding(12)
            .width(Length::Fixed(255.0))
            .height(Length::Fill)
            .style(theme::panel_container(mode))
            .into()
    }

    fn view_customize_diff(&self) -> Element<'_, Message> {
        let mode = self.theme_mode;
        let t = mode.tokens();

        let mut pick_btn = button(text("Carpeta").size(12))
            .padding([7, 12])
            .style(theme::secondary_button(mode));
        if !self.busy {
            pick_btn = pick_btn.on_press(Message::PickFolderRequested);
        }

        let mut rescan_btn = button(text("Actualizar").size(12))
            .padding([7, 12])
            .style(theme::secondary_button(mode));
        if !self.busy && self.selected_folder.is_some() {
            rescan_btn = rescan_btn.on_press(Message::RescanRequested);
        }

        let can_apply = !self.busy && self.plan.as_ref().is_some_and(|p| p.movable_count() > 0);
        let mut apply_btn = button(text("Aplicar").size(12))
            .padding([7, 16])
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

        let filter_section: Element<'_, Message> = if self.plan.is_some() {
            row![
                text_input("Buscar archivo o carpeta...", &self.diff_search)
                    .on_input(Message::DiffSearchChanged)
                    .style(theme::hud_input(mode))
                    .size(12)
                    .width(Length::Fill),
                filter_button(mode, "Todos", DiffFilter::All, self.diff_filter),
                filter_button(mode, "Mover", DiffFilter::Move, self.diff_filter),
                filter_button(mode, "Proyectos", DiffFilter::Protected, self.diff_filter),
                filter_button(mode, "Colisiones", DiffFilter::Collision, self.diff_filter),
            ]
            .spacing(6)
            .align_y(Alignment::Center)
            .into()
        } else {
            Space::with_height(Length::Shrink).into()
        };

        let table_header = row![
            text("Archivo")
                .size(11)
                .color(t.muted)
                .width(Length::FillPortion(3)),
            text("Carpeta")
                .size(11)
                .color(t.muted)
                .width(Length::FillPortion(2)),
            text("Destino")
                .size(11)
                .color(t.muted)
                .width(Length::FillPortion(4)),
        ]
        .padding([4, 10]);

        let diff_rows: Element<'_, Message> =
            if let Some(plan) = &self.plan {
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
                        PlannedAction::Move => ("Mover", t.emerald),
                        PlannedAction::ProtectedProject => ("Protegido", t.amber),
                        PlannedAction::Collision => ("Colisión", t.red),
                        PlannedAction::Skip => ("Omitido", t.muted),
                    };

                    let row_btn = button(
                        row![
                            column![
                                text(src_name).size(12).color(t.text),
                                text(tag).size(10).color(color),
                            ]
                            .spacing(2)
                            .width(Length::FillPortion(3)),
                            text(&op.category)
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
                    .padding([8, 10])
                    .width(Length::Fill)
                    .style(theme::selectable_item(mode, is_selected))
                    .on_press(Message::SelectOperation(op.id));

                    list = list.push(row_btn);
                }
                scrollable(list).height(Length::Fill).into()
            } else {
                container(
                text("Selecciona una carpeta para revisar y ajustar cada archivo antes de moverlo.")
                    .size(13)
                    .color(t.muted),
            )
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
            };

        container(
            column![
                toolbar,
                text(&self.status_message).size(12).color(t.muted),
                filter_section,
                horizontal_rule(1),
                table_header,
                diff_rows,
            ]
            .spacing(10),
        )
        .padding(14)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::panel_container(mode))
        .into()
    }

    fn view_customize_inspector(&self) -> Element<'_, Message> {
        let mode = self.theme_mode;
        let t = mode.tokens();

        let selected_op = self.selected_op_id.and_then(|op_id| {
            self.plan
                .as_ref()
                .and_then(|plan| plan.operations.iter().find(|o| o.id == op_id))
        });

        let inspector_section: Element<'_, Message> = if let Some(op) = selected_op {
            let name = op
                .source
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("?");

            column![
                text(name).size(13).color(t.accent),
                text("Carpeta").size(11).color(t.muted),
                text_input("Carpeta destino", &self.inspector_category)
                    .on_input(Message::InspectorCategoryChanged)
                    .style(theme::hud_input(mode))
                    .size(12),
                text("Autor").size(11).color(t.muted),
                text_input("Opcional", &self.inspector_author)
                    .on_input(Message::InspectorAuthorChanged)
                    .style(theme::hud_input(mode))
                    .size(12),
                text("Título").size(11).color(t.muted),
                text_input("Opcional", &self.inspector_title)
                    .on_input(Message::InspectorTitleChanged)
                    .style(theme::hud_input(mode))
                    .size(12),
                text("Año").size(11).color(t.muted),
                text_input("Opcional", &self.inspector_year)
                    .on_input(Message::InspectorYearChanged)
                    .style(theme::hud_input(mode))
                    .size(12),
                button(text("Actualizar destino").size(12))
                    .width(Length::Fill)
                    .padding([8, 10])
                    .style(theme::primary_button(mode))
                    .on_press(Message::ApplyInspectorChanges),
            ]
            .spacing(6)
            .into()
        } else {
            text("Haz clic en un archivo de la lista para editar su carpeta o metadatos.")
                .size(12)
                .color(t.muted)
                .into()
        };

        let mut history_list = Column::new().spacing(6);
        for batch in self.batches.iter().take(5) {
            let ts = batch.timestamp.format("%d/%m %H:%M").to_string();
            let status_row: Element<'_, Message> = if batch.rolled_back {
                text("Revertido").size(10).color(t.muted).into()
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
                            text(format!("{} archivos", batch.moves.len()))
                                .size(12)
                                .color(t.text),
                            text(ts).size(10).color(t.muted),
                        ]
                        .spacing(2),
                        Space::with_width(Length::Fill),
                        status_row,
                    ]
                    .align_y(Alignment::Center),
                )
                .padding([7, 10])
                .width(Length::Fill)
                .style(theme::elevated_card(mode)),
            );
        }

        container(
            column![
                text("Editar archivo").size(12).color(t.muted),
                horizontal_rule(1),
                inspector_section,
                Space::with_height(Length::Fixed(8.0)),
                horizontal_rule(1),
                text("Historial").size(12).color(t.muted),
                scrollable(history_list).height(Length::Fill),
            ]
            .spacing(8),
        )
        .padding(12)
        .width(Length::Fixed(275.0))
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
        .padding([5, 9])
        .style(theme::selectable_item(mode, current == target))
        .on_press(Message::DiffFilterChanged(target))
        .into()
}

fn hidden_scrollbar() -> scrollable::Direction {
    scrollable::Direction::Vertical(
        scrollable::Scrollbar::new()
            .width(0)
            .scroller_width(0)
            .margin(0),
    )
}

fn non_empty(s: &str) -> Option<String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}
