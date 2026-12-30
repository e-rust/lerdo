//! Os componentes dos forms com as propriedades tipadas e a struct de cada form, com os
//! componentes resolvidos ao abrir (`self.edtNome.set_text(ui, ...)`).
//! Gerado pela IDE do Aylis a cada "Gerar código": não edite.

#![allow(non_snake_case, dead_code, unused_imports, clippy::too_many_arguments)]

use aylis::prelude::handles::{self, Handle};
use aylis::prelude::{ComponentId, PropValue, Ui};

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BadgeStyle {
    #[default]
    Default,
    Counter,
    Danger,
    Info,
    Live,
    Outline,
    Primary,
    Success,
    Warning,
}

impl aylis::prelude::PropEnum for BadgeStyle {
    const NAMES: &'static [&'static str] = &["", "counter", "danger", "info", "live", "outline", "primary", "success", "warning"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Counter, Self::Danger, Self::Info, Self::Live, Self::Outline, Self::Primary, Self::Success, Self::Warning].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonStyle {
    #[default]
    Default,
    Accent,
    Danger,
    Elevated,
    Fab,
    FabExtended,
    Flat,
    Ghost,
    Glass,
    GlassProminent,
    Glossy,
    Icon,
    IconFilled,
    IconOutlined,
    IconTonal,
    Info,
    Link,
    Negative,
    Outline,
    Pill,
    Positive,
    Push,
    Reveal,
    Round,
    Rounded,
    Secondary,
    Success,
    Text,
    Tonal,
    Unelevated,
    Warning,
}

impl aylis::prelude::PropEnum for ButtonStyle {
    const NAMES: &'static [&'static str] = &["", "accent", "danger", "elevated", "fab", "fab_extended", "flat", "ghost", "glass", "glass_prominent", "glossy", "icon", "icon_filled", "icon_outlined", "icon_tonal", "info", "link", "negative", "outline", "pill", "positive", "push", "reveal", "round", "rounded", "secondary", "success", "text", "tonal", "unelevated", "warning"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Accent, Self::Danger, Self::Elevated, Self::Fab, Self::FabExtended, Self::Flat, Self::Ghost, Self::Glass, Self::GlassProminent, Self::Glossy, Self::Icon, Self::IconFilled, Self::IconOutlined, Self::IconTonal, Self::Info, Self::Link, Self::Negative, Self::Outline, Self::Pill, Self::Positive, Self::Push, Self::Reveal, Self::Round, Self::Rounded, Self::Secondary, Self::Success, Self::Text, Self::Tonal, Self::Unelevated, Self::Warning].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChartSeriesFill {
    #[default]
    None,
    Origin,
    Start,
    End,
    Series,
}

impl aylis::prelude::PropEnum for ChartSeriesFill {
    const NAMES: &'static [&'static str] = &["none", "origin", "start", "end", "series"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::None, Self::Origin, Self::Start, Self::End, Self::Series].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChartSeriesKind {
    #[default]
    Line,
    Bar,
    Area,
    Scatter,
}

impl aylis::prelude::PropEnum for ChartSeriesKind {
    const NAMES: &'static [&'static str] = &["line", "bar", "area", "scatter"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Line, Self::Bar, Self::Area, Self::Scatter].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChartSeriesPoint {
    #[default]
    Circle,
    Square,
    Triangle,
    Diamond,
    Cross,
    None,
}

impl aylis::prelude::PropEnum for ChartSeriesPoint {
    const NAMES: &'static [&'static str] = &["circle", "square", "triangle", "diamond", "cross", "none"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Circle, Self::Square, Self::Triangle, Self::Diamond, Self::Cross, Self::None].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChartStyle {
    #[default]
    Default,
    Heatmap,
    Sankey,
    Sparkline,
    Waffle,
}

impl aylis::prelude::PropEnum for ChartStyle {
    const NAMES: &'static [&'static str] = &["", "heatmap", "sankey", "sparkline", "waffle"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Heatmap, Self::Sankey, Self::Sparkline, Self::Waffle].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CheckBoxStyle {
    #[default]
    Default,
    Round,
}

impl aylis::prelude::PropEnum for CheckBoxStyle {
    const NAMES: &'static [&'static str] = &["", "round"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Round].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColumnSpecKind {
    #[default]
    Text,
    Icon,
    Image,
}

impl aylis::prelude::PropEnum for ColumnSpecKind {
    const NAMES: &'static [&'static str] = &["text", "icon", "image"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Text, Self::Icon, Self::Image].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ComboBoxStyle {
    #[default]
    Default,
    Outlined,
}

impl aylis::prelude::PropEnum for ComboBoxStyle {
    const NAMES: &'static [&'static str] = &["", "outlined"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Outlined].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DataGridStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for DataGridStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EditStyle {
    #[default]
    Default,
    Filled,
    Flat,
    Outlined,
    Search,
}

impl aylis::prelude::PropEnum for EditStyle {
    const NAMES: &'static [&'static str] = &["", "filled", "flat", "outlined", "search"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Filled, Self::Flat, Self::Outlined, Self::Search].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EllipseStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for EllipseStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EmptyStateStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for EmptyStateStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FirewallStatusBlock {
    #[default]
    None,
    Unknown,
    Rule,
    NotAllowed,
    AllInbound,
}

impl aylis::prelude::PropEnum for FirewallStatusBlock {
    const NAMES: &'static [&'static str] = &["none", "unknown", "rule", "not_allowed", "all_inbound"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::None, Self::Unknown, Self::Rule, Self::NotAllowed, Self::AllInbound].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FlowLayoutStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for FlowLayoutStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FormName {
    #[default]
    Default,
    FrmPrincipal,
    FrmNovoProjeto,
    FrmProjeto,
    FrmAmbiente,
    FraMiniatura,
    FraCaixa,
    FraDados,
    FraGaleria,
    FraCopias,
    FraTreino,
    FraTestar,
    FraComparar,
    FraZoom,
    FraOpcao,
    FraGrupoOpcoes,
    FraAvancado,
    FraAnotar,
    FrmDatasets,
    FraForma,
    FraPonto,
    FraCamera,
    FraTrechos,
    FraTabela,
    FraTesteTabela,
}

impl aylis::prelude::PropEnum for FormName {
    const NAMES: &'static [&'static str] = &["", "frmPrincipal", "frmNovoProjeto", "frmProjeto", "frmAmbiente", "fraMiniatura", "fraCaixa", "fraDados", "fraGaleria", "fraCopias", "fraTreino", "fraTestar", "fraComparar", "fraZoom", "fraOpcao", "fraGrupoOpcoes", "fraAvancado", "fraAnotar", "frmDatasets", "fraForma", "fraPonto", "fraCamera", "fraTrechos", "fraTabela", "fraTesteTabela"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::FrmPrincipal, Self::FrmNovoProjeto, Self::FrmProjeto, Self::FrmAmbiente, Self::FraMiniatura, Self::FraCaixa, Self::FraDados, Self::FraGaleria, Self::FraCopias, Self::FraTreino, Self::FraTestar, Self::FraComparar, Self::FraZoom, Self::FraOpcao, Self::FraGrupoOpcoes, Self::FraAvancado, Self::FraAnotar, Self::FrmDatasets, Self::FraForma, Self::FraPonto, Self::FraCamera, Self::FraTrechos, Self::FraTabela, Self::FraTesteTabela].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FormStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for FormStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FrameStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for FrameStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GridLayoutStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for GridLayoutStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GridTotalFunction {
    #[default]
    Sum,
    Avg,
    Min,
    Max,
    Count,
}

impl aylis::prelude::PropEnum for GridTotalFunction {
    const NAMES: &'static [&'static str] = &["sum", "avg", "min", "max", "count"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Sum, Self::Avg, Self::Min, Self::Max, Self::Count].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GroupBoxStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for GroupBoxStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for ImageStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LabelStyle {
    #[default]
    Default,
    Caption,
    Error,
    Heading,
    Kbd,
    Link,
    Mono,
    Muted,
    Title,
}

impl aylis::prelude::PropEnum for LabelStyle {
    const NAMES: &'static [&'static str] = &["", "caption", "error", "heading", "kbd", "link", "mono", "muted", "title"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Caption, Self::Error, Self::Heading, Self::Kbd, Self::Link, Self::Mono, Self::Muted, Self::Title].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LayoutStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for LayoutStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListBoxStyle {
    #[default]
    Default,
    Flat,
}

impl aylis::prelude::PropEnum for ListBoxStyle {
    const NAMES: &'static [&'static str] = &["", "flat"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Flat].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListViewStyle {
    #[default]
    Default,
    Flat,
}

impl aylis::prelude::PropEnum for ListViewStyle {
    const NAMES: &'static [&'static str] = &["", "flat"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Flat].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MemoStyle {
    #[default]
    Default,
    Flat,
}

impl aylis::prelude::PropEnum for MemoStyle {
    const NAMES: &'static [&'static str] = &["", "flat"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Flat].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NumberBoxStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for NumberBoxStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PaginationStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for PaginationStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PanelStyle {
    #[default]
    Default,
    Appbar,
    Card,
    Filled,
    Flat,
    Glass,
    Outlined,
    Overlay,
    Reveal,
    Sidebar,
}

impl aylis::prelude::PropEnum for PanelStyle {
    const NAMES: &'static [&'static str] = &["", "appbar", "card", "filled", "flat", "glass", "outlined", "overlay", "reveal", "sidebar"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Appbar, Self::Card, Self::Filled, Self::Flat, Self::Glass, Self::Outlined, Self::Overlay, Self::Reveal, Self::Sidebar].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PathStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for PathStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PopoverStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for PopoverStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressBarStyle {
    #[default]
    Default,
    Danger,
    Success,
    Thin,
}

impl aylis::prelude::PropEnum for ProgressBarStyle {
    const NAMES: &'static [&'static str] = &["", "danger", "success", "thin"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Danger, Self::Success, Self::Thin].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RadioGroupStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for RadioGroupStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RectangleStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for RectangleStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollBoxStyle {
    #[default]
    Default,
    Horizontal,
    Refresh,
}

impl aylis::prelude::PropEnum for ScrollBoxStyle {
    const NAMES: &'static [&'static str] = &["", "horizontal", "refresh"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Horizontal, Self::Refresh].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SeekBarStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for SeekBarStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SplitterStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for SplitterStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabControlStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for TabControlStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabItemStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for TabItemStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemeName {
    #[default]
    Default,
    AylisLight,
    AylisDark,
    Material3Light,
    Material3Dark,
    Material2Light,
    Material2Dark,
    Android7Light,
    Android7Dark,
    IOS26Light,
    IOS26Dark,
    IOS13Light,
    IOS13Dark,
    IOS7Light,
    WinUI3Light,
    WinUI3Dark,
    Windows11Light,
    Windows11Dark,
    Windows10Light,
    Windows10Dark,
    Win32,
    Windows7,
    WindowsPhoneDark,
    WindowsPhoneLight,
    Vuetify3Light,
    Vuetify3Dark,
    Bootstrap5Light,
    Bootstrap5Dark,
    ShadcnUiLight,
    ShadcnUiDark,
    AntDesign5Light,
    AntDesign5Dark,
    ChakraUILight,
    ChakraUIDark,
    Quasar2Light,
    Quasar2Dark,
    Lerdo,
}

impl aylis::prelude::PropEnum for ThemeName {
    const NAMES: &'static [&'static str] = &["", "Aylis Light", "Aylis Dark", "Material 3 Light", "Material 3 Dark", "Material 2 Light", "Material 2 Dark", "Android 7 Light", "Android 7 Dark", "iOS 26 Light", "iOS 26 Dark", "iOS 13 Light", "iOS 13 Dark", "iOS 7 Light", "WinUI 3 Light", "WinUI 3 Dark", "Windows 11 Light", "Windows 11 Dark", "Windows 10 Light", "Windows 10 Dark", "Win32", "Windows 7", "Windows Phone Dark", "Windows Phone Light", "Vuetify 3 Light", "Vuetify 3 Dark", "Bootstrap 5 Light", "Bootstrap 5 Dark", "shadcn/ui Light", "shadcn/ui Dark", "Ant Design 5 Light", "Ant Design 5 Dark", "Chakra UI Light", "Chakra UI Dark", "Quasar 2 Light", "Quasar 2 Dark", "Lerdo"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::AylisLight, Self::AylisDark, Self::Material3Light, Self::Material3Dark, Self::Material2Light, Self::Material2Dark, Self::Android7Light, Self::Android7Dark, Self::IOS26Light, Self::IOS26Dark, Self::IOS13Light, Self::IOS13Dark, Self::IOS7Light, Self::WinUI3Light, Self::WinUI3Dark, Self::Windows11Light, Self::Windows11Dark, Self::Windows10Light, Self::Windows10Dark, Self::Win32, Self::Windows7, Self::WindowsPhoneDark, Self::WindowsPhoneLight, Self::Vuetify3Light, Self::Vuetify3Dark, Self::Bootstrap5Light, Self::Bootstrap5Dark, Self::ShadcnUiLight, Self::ShadcnUiDark, Self::AntDesign5Light, Self::AntDesign5Dark, Self::ChakraUILight, Self::ChakraUIDark, Self::Quasar2Light, Self::Quasar2Dark, Self::Lerdo].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VideoPlayerStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for VideoPlayerStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSeries {
    pub name: String,
    pub values: Vec<f64>,
    pub x: Vec<f64>,
    pub radius: Vec<f64>,
    pub kind: ChartSeriesKind,
    pub right_axis: bool,
    pub color: Option<aylis::prelude::Color>,
    pub width: Option<f64>,
    pub dash: Vec<f64>,
    pub point: ChartSeriesPoint,
    pub fill: ChartSeriesFill,
    pub fill_series: i64,
    pub hidden: bool,
}

impl ChartSeries {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            values: v.get("values").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default(),
            x: v.get("x").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default(),
            radius: v.get("radius").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default(),
            kind: v.get("kind").and_then(|x| x.as_str()).and_then(<ChartSeriesKind as aylis::prelude::PropEnum>::from_name).or_else(|| <ChartSeriesKind as aylis::prelude::PropEnum>::from_index(0)).expect("enum"),
            right_axis: v.get("right_axis").and_then(|x| x.as_bool()).unwrap_or_default(),
            color: v.get("color").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
            width: v.get("width").and_then(|x| x.as_f64()),
            dash: v.get("dash").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default(),
            point: v.get("point").and_then(|x| x.as_str()).and_then(<ChartSeriesPoint as aylis::prelude::PropEnum>::from_name).or_else(|| <ChartSeriesPoint as aylis::prelude::PropEnum>::from_index(0)).expect("enum"),
            fill: v.get("fill").and_then(|x| x.as_str()).and_then(<ChartSeriesFill as aylis::prelude::PropEnum>::from_name).or_else(|| <ChartSeriesFill as aylis::prelude::PropEnum>::from_index(0)).expect("enum"),
            fill_series: v.get("fill_series").and_then(|x| x.as_i64()).unwrap_or_default(),
            hidden: v.get("hidden").and_then(|x| x.as_bool()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert("values".into(), aylis::json::serde_json::Value::from(self.values.clone()));
        m.insert("x".into(), aylis::json::serde_json::Value::from(self.x.clone()));
        m.insert("radius".into(), aylis::json::serde_json::Value::from(self.radius.clone()));
        m.insert("kind".into(), aylis::json::serde_json::Value::from(aylis::prelude::PropEnum::name(self.kind)));
        m.insert("right_axis".into(), aylis::json::serde_json::Value::from(self.right_axis));
        if let Some(x) = self.color {
            m.insert("color".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        if let Some(x) = self.width {
            m.insert("width".into(), aylis::json::serde_json::Value::from(x));
        }
        m.insert("dash".into(), aylis::json::serde_json::Value::from(self.dash.clone()));
        m.insert("point".into(), aylis::json::serde_json::Value::from(aylis::prelude::PropEnum::name(self.point)));
        m.insert("fill".into(), aylis::json::serde_json::Value::from(aylis::prelude::PropEnum::name(self.fill)));
        m.insert("fill_series".into(), aylis::json::serde_json::Value::from(self.fill_series));
        m.insert("hidden".into(), aylis::json::serde_json::Value::from(self.hidden));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ChartSeries {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnSpec {
    pub field: String,
    pub title: String,
    pub hint: String,
    pub width: Option<f64>,
    pub read_only: bool,
    pub color: Option<aylis::prelude::Color>,
    pub text_color: Option<aylis::prelude::Color>,
    pub kind: ColumnSpecKind,
}

impl ColumnSpec {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            field: v.get("field").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            title: v.get("title").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            hint: v.get("hint").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            width: v.get("width").and_then(|x| x.as_f64()),
            read_only: v.get("read_only").and_then(|x| x.as_bool()).unwrap_or_default(),
            color: v.get("color").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
            text_color: v.get("text_color").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
            kind: v.get("kind").and_then(|x| x.as_str()).and_then(<ColumnSpecKind as aylis::prelude::PropEnum>::from_name).or_else(|| <ColumnSpecKind as aylis::prelude::PropEnum>::from_index(0)).expect("enum"),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("field".into(), aylis::json::serde_json::Value::from(self.field.clone()));
        m.insert("title".into(), aylis::json::serde_json::Value::from(self.title.clone()));
        m.insert("hint".into(), aylis::json::serde_json::Value::from(self.hint.clone()));
        if let Some(x) = self.width {
            m.insert("width".into(), aylis::json::serde_json::Value::from(x));
        }
        m.insert("read_only".into(), aylis::json::serde_json::Value::from(self.read_only));
        if let Some(x) = self.color {
            m.insert("color".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        if let Some(x) = self.text_color {
            m.insert("text_color".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        m.insert("kind".into(), aylis::json::serde_json::Value::from(aylis::prelude::PropEnum::name(self.kind)));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ColumnSpec {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct DiskSpace {
    pub available: f64,
    pub free: f64,
    pub total: f64,
}

impl DiskSpace {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            available: v.get("available").and_then(|x| x.as_f64()).unwrap_or_default(),
            free: v.get("free").and_then(|x| x.as_f64()).unwrap_or_default(),
            total: v.get("total").and_then(|x| x.as_f64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("available".into(), aylis::json::serde_json::Value::from(self.available));
        m.insert("free".into(), aylis::json::serde_json::Value::from(self.free));
        m.insert("total".into(), aylis::json::serde_json::Value::from(self.total));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for DiskSpace {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct FilterParam {
    pub name: String,
    pub value: String,
}

impl FilterParam {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            value: v.get("value").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert("value".into(), aylis::json::serde_json::Value::from(self.value.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for FilterParam {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct FirewallStatus {
    pub allowed: bool,
    pub block: FirewallStatusBlock,
    pub public_network: bool,
}

impl FirewallStatus {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            allowed: v.get("allowed").and_then(|x| x.as_bool()).unwrap_or_default(),
            block: v.get("block").and_then(|x| x.as_str()).and_then(<FirewallStatusBlock as aylis::prelude::PropEnum>::from_name).or_else(|| <FirewallStatusBlock as aylis::prelude::PropEnum>::from_index(0)).expect("enum"),
            public_network: v.get("public_network").and_then(|x| x.as_bool()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("allowed".into(), aylis::json::serde_json::Value::from(self.allowed));
        m.insert("block".into(), aylis::json::serde_json::Value::from(aylis::prelude::PropEnum::name(self.block)));
        m.insert("public_network".into(), aylis::json::serde_json::Value::from(self.public_network));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for FirewallStatus {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct GpuInfo {
    pub name: String,
    pub vendor: String,
    pub vendor_id: i64,
    pub device_id: i64,
    pub driver: String,
    pub node: String,
    pub render_node: String,
}

impl GpuInfo {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            vendor: v.get("vendor").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            vendor_id: v.get("vendor_id").and_then(|x| x.as_i64()).unwrap_or_default(),
            device_id: v.get("device_id").and_then(|x| x.as_i64()).unwrap_or_default(),
            driver: v.get("driver").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            node: v.get("node").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            render_node: v.get("render_node").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert("vendor".into(), aylis::json::serde_json::Value::from(self.vendor.clone()));
        m.insert("vendor_id".into(), aylis::json::serde_json::Value::from(self.vendor_id));
        m.insert("device_id".into(), aylis::json::serde_json::Value::from(self.device_id));
        m.insert("driver".into(), aylis::json::serde_json::Value::from(self.driver.clone()));
        m.insert("node".into(), aylis::json::serde_json::Value::from(self.node.clone()));
        m.insert("render_node".into(), aylis::json::serde_json::Value::from(self.render_node.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for GpuInfo {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct GridTotal {
    pub field: String,
    pub function: GridTotalFunction,
}

impl GridTotal {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            field: v.get("field").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            function: v.get("function").and_then(|x| x.as_str()).and_then(<GridTotalFunction as aylis::prelude::PropEnum>::from_name).or_else(|| <GridTotalFunction as aylis::prelude::PropEnum>::from_index(0)).expect("enum"),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("field".into(), aylis::json::serde_json::Value::from(self.field.clone()));
        m.insert("function".into(), aylis::json::serde_json::Value::from(aylis::prelude::PropEnum::name(self.function)));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for GridTotal {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ImagePoint {
    pub x: f64,
    pub y: f64,
}

impl ImagePoint {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            x: v.get("x").and_then(|x| x.as_f64()).unwrap_or_default(),
            y: v.get("y").and_then(|x| x.as_f64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("x".into(), aylis::json::serde_json::Value::from(self.x));
        m.insert("y".into(), aylis::json::serde_json::Value::from(self.y));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ImagePoint {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ImageRect {
    pub x: f64,
    pub y: f64,
    pub width: Option<f64>,
    pub height: Option<f64>,
}

impl ImageRect {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            x: v.get("x").and_then(|x| x.as_f64()).unwrap_or_default(),
            y: v.get("y").and_then(|x| x.as_f64()).unwrap_or_default(),
            width: v.get("width").and_then(|x| x.as_f64()),
            height: v.get("height").and_then(|x| x.as_f64()),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("x".into(), aylis::json::serde_json::Value::from(self.x));
        m.insert("y".into(), aylis::json::serde_json::Value::from(self.y));
        if let Some(x) = self.width {
            m.insert("width".into(), aylis::json::serde_json::Value::from(x));
        }
        if let Some(x) = self.height {
            m.insert("height".into(), aylis::json::serde_json::Value::from(x));
        }
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ImageRect {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct IndexDef {
    pub name: String,
    pub fields: String,
}

impl IndexDef {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            fields: v.get("fields").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert("fields".into(), aylis::json::serde_json::Value::from(self.fields.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for IndexDef {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct LineColor {
    pub line: i64,
    pub color: Option<aylis::prelude::Color>,
}

impl LineColor {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            line: v.get("line").and_then(|x| x.as_i64()).unwrap_or_default(),
            color: v.get("color").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("line".into(), aylis::json::serde_json::Value::from(self.line));
        if let Some(x) = self.color {
            m.insert("color".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for LineColor {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ListViewItem {
    pub title: String,
    pub detail: String,
}

impl ListViewItem {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            title: v.get("title").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            detail: v.get("detail").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("title".into(), aylis::json::serde_json::Value::from(self.title.clone()));
        m.insert("detail".into(), aylis::json::serde_json::Value::from(self.detail.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ListViewItem {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct MasterField {
    pub field: String,
    pub master_field: String,
}

impl MasterField {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            field: v.get("field").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            master_field: v.get("master_field").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("field".into(), aylis::json::serde_json::Value::from(self.field.clone()));
        m.insert("master_field".into(), aylis::json::serde_json::Value::from(self.master_field.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for MasterField {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct OutputSpec {
    pub name: String,
    pub volume: f64,
    pub delay_ms: f64,
}

impl OutputSpec {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            volume: v.get("volume").and_then(|x| x.as_f64()).unwrap_or_default(),
            delay_ms: v.get("delay_ms").and_then(|x| x.as_f64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert("volume".into(), aylis::json::serde_json::Value::from(self.volume));
        m.insert("delay_ms".into(), aylis::json::serde_json::Value::from(self.delay_ms));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for OutputSpec {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ResourceUsage {
    pub memory_total: f64,
    pub memory_available: f64,
    pub process_memory: f64,
    pub process_cpu: f64,
    pub cpu_count: i64,
    pub system_cpu: f64,
}

impl ResourceUsage {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            memory_total: v.get("memory_total").and_then(|x| x.as_f64()).unwrap_or_default(),
            memory_available: v.get("memory_available").and_then(|x| x.as_f64()).unwrap_or_default(),
            process_memory: v.get("process_memory").and_then(|x| x.as_f64()).unwrap_or_default(),
            process_cpu: v.get("process_cpu").and_then(|x| x.as_f64()).unwrap_or_default(),
            cpu_count: v.get("cpu_count").and_then(|x| x.as_i64()).unwrap_or_default(),
            system_cpu: v.get("system_cpu").and_then(|x| x.as_f64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("memory_total".into(), aylis::json::serde_json::Value::from(self.memory_total));
        m.insert("memory_available".into(), aylis::json::serde_json::Value::from(self.memory_available));
        m.insert("process_memory".into(), aylis::json::serde_json::Value::from(self.process_memory));
        m.insert("process_cpu".into(), aylis::json::serde_json::Value::from(self.process_cpu));
        m.insert("cpu_count".into(), aylis::json::serde_json::Value::from(self.cpu_count));
        m.insert("system_cpu".into(), aylis::json::serde_json::Value::from(self.system_cpu));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ResourceUsage {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct Suggestion {
    pub label: String,
    pub detail: String,
    pub insert: String,
    pub kind: String,
}

impl Suggestion {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            label: v.get("label").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            detail: v.get("detail").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            insert: v.get("insert").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            kind: v.get("kind").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("label".into(), aylis::json::serde_json::Value::from(self.label.clone()));
        m.insert("detail".into(), aylis::json::serde_json::Value::from(self.detail.clone()));
        m.insert("insert".into(), aylis::json::serde_json::Value::from(self.insert.clone()));
        m.insert("kind".into(), aylis::json::serde_json::Value::from(self.kind.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for Suggestion {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct SyntaxToken {
    pub name: String,
    pub words: Vec<String>,
    pub prefix: String,
    pub color: Option<aylis::prelude::Color>,
}

impl SyntaxToken {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            words: v.get("words").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default(),
            prefix: v.get("prefix").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            color: v.get("color").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert("words".into(), aylis::json::serde_json::Value::from(self.words.clone()));
        m.insert("prefix".into(), aylis::json::serde_json::Value::from(self.prefix.clone()));
        if let Some(x) = self.color {
            m.insert("color".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for SyntaxToken {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct TextRange {
    pub start: i64,
    pub end: i64,
}

impl TextRange {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            start: v.get("start").and_then(|x| x.as_i64()).unwrap_or_default(),
            end: v.get("end").and_then(|x| x.as_i64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("start".into(), aylis::json::serde_json::Value::from(self.start));
        m.insert("end".into(), aylis::json::serde_json::Value::from(self.end));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for TextRange {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct TextRect {
    pub start: i64,
    pub end: i64,
    pub left: f64,
    pub top: f64,
    pub width: Option<f64>,
    pub height: Option<f64>,
}

impl TextRect {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            start: v.get("start").and_then(|x| x.as_i64()).unwrap_or_default(),
            end: v.get("end").and_then(|x| x.as_i64()).unwrap_or_default(),
            left: v.get("left").and_then(|x| x.as_f64()).unwrap_or_default(),
            top: v.get("top").and_then(|x| x.as_f64()).unwrap_or_default(),
            width: v.get("width").and_then(|x| x.as_f64()),
            height: v.get("height").and_then(|x| x.as_f64()),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("start".into(), aylis::json::serde_json::Value::from(self.start));
        m.insert("end".into(), aylis::json::serde_json::Value::from(self.end));
        m.insert("left".into(), aylis::json::serde_json::Value::from(self.left));
        m.insert("top".into(), aylis::json::serde_json::Value::from(self.top));
        if let Some(x) = self.width {
            m.insert("width".into(), aylis::json::serde_json::Value::from(x));
        }
        if let Some(x) = self.height {
            m.insert("height".into(), aylis::json::serde_json::Value::from(x));
        }
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for TextRect {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct TextStyleRange {
    pub start: i64,
    pub end: i64,
    pub color: Option<aylis::prelude::Color>,
    pub fill: Option<aylis::prelude::Color>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikeout: bool,
    pub style: String,
}

impl TextStyleRange {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            start: v.get("start").and_then(|x| x.as_i64()).unwrap_or_default(),
            end: v.get("end").and_then(|x| x.as_i64()).unwrap_or_default(),
            color: v.get("color").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
            fill: v.get("fill").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
            bold: v.get("bold").and_then(|x| x.as_bool()).unwrap_or_default(),
            italic: v.get("italic").and_then(|x| x.as_bool()).unwrap_or_default(),
            underline: v.get("underline").and_then(|x| x.as_bool()).unwrap_or_default(),
            strikeout: v.get("strikeout").and_then(|x| x.as_bool()).unwrap_or_default(),
            style: v.get("style").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("start".into(), aylis::json::serde_json::Value::from(self.start));
        m.insert("end".into(), aylis::json::serde_json::Value::from(self.end));
        if let Some(x) = self.color {
            m.insert("color".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        if let Some(x) = self.fill {
            m.insert("fill".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        m.insert("bold".into(), aylis::json::serde_json::Value::from(self.bold));
        m.insert("italic".into(), aylis::json::serde_json::Value::from(self.italic));
        m.insert("underline".into(), aylis::json::serde_json::Value::from(self.underline));
        m.insert("strikeout".into(), aylis::json::serde_json::Value::from(self.strikeout));
        m.insert("style".into(), aylis::json::serde_json::Value::from(self.style.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for TextStyleRange {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}
include!("components/classes/ApplicationEvents.rs");
include!("components/classes/Badge.rs");
include!("components/classes/Button.rs");
include!("components/classes/Chart.rs");
include!("components/classes/CheckBox.rs");
include!("components/classes/ClientDataSet.rs");
include!("components/classes/ComboBox.rs");
include!("components/classes/DataGrid.rs");
include!("components/classes/DataSource.rs");
include!("components/classes/Edit.rs");
include!("components/classes/Ellipse.rs");
include!("components/classes/EmptyState.rs");
include!("components/classes/FlowLayout.rs");
include!("components/classes/Form.rs");
include!("components/classes/Frame.rs");
include!("components/classes/GridLayout.rs");
include!("components/classes/GroupBox.rs");
include!("components/classes/Image.rs");
include!("components/classes/Label.rs");
include!("components/classes/Layout.rs");
include!("components/classes/ListBox.rs");
include!("components/classes/ListView.rs");
include!("components/classes/Memo.rs");
include!("components/classes/NumberBox.rs");
include!("components/classes/OpenDialog.rs");
include!("components/classes/Pagination.rs");
include!("components/classes/Panel.rs");
include!("components/classes/Path.rs");
include!("components/classes/Popover.rs");
include!("components/classes/ProgressBar.rs");
include!("components/classes/RadioGroup.rs");
include!("components/classes/Rectangle.rs");
include!("components/classes/SaveDialog.rs");
include!("components/classes/ScrollBox.rs");
include!("components/classes/SeekBar.rs");
include!("components/classes/Splitter.rs");
include!("components/classes/TabControl.rs");
include!("components/classes/TabItem.rs");
include!("components/classes/Timer.rs");
include!("components/classes/VideoPlayer.rs");
include!("components/forms/principal.rs");
include!("components/forms/novo_projeto.rs");
include!("components/forms/projeto.rs");
include!("components/forms/ambiente.rs");
include!("components/forms/framiniatura.rs");
include!("components/forms/fracaixa.rs");
include!("components/forms/fradados.rs");
include!("components/forms/fragaleria.rs");
include!("components/forms/fracopias.rs");
include!("components/forms/fratreino.rs");
include!("components/forms/fratestar.rs");
include!("components/forms/fracomparar.rs");
include!("components/forms/frazoom.rs");
include!("components/forms/fraopcao.rs");
include!("components/forms/fragrupoopcoes.rs");
include!("components/forms/fraavancado.rs");
include!("components/forms/fraanotar.rs");
include!("components/forms/datasets.rs");
include!("components/forms/fraforma.rs");
include!("components/forms/fraponto.rs");
include!("components/forms/fracamera.rs");
include!("components/forms/fratrechos.rs");
include!("components/forms/fratabela.rs");
include!("components/forms/fratestetabela.rs");
