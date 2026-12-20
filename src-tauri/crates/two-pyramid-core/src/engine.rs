//! 面向外部接入的最小稳定门面。
//!
//! Phase 1 先覆盖最常用的三件事：探测、结构分析、转换。它复用既有管线，
//! 不另造引擎；取消、进度事件与更完整的报告会在后续阶段接入。
//!
//! ```no_run
//! use two_pyramid_core::{ConvertOptions, ConvertRequest, Engine, EngineConfig, Output, Target};
//!
//! let engine = Engine::new(EngineConfig::default())?;
//! let info = engine.probe("demo.zip")?;
//! println!(
//!     "{:?} ({} files)",
//!     info.version_label,
//!     info.file_count
//! );
//!
//! let report = engine.convert(&ConvertRequest {
//!     source: "demo.zip".into(),
//!     target: Target::parse("1.21.4")?,
//!     output: Output::Directory("out".into()),
//!     options: ConvertOptions::default(),
//! })?;
//! println!("{}", report.output.display());
//! # Ok::<(), two_pyramid_core::Error>(())
//! ```

use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::pack::analysis::{analyze_dir, analyze_zip, PackAnalysis};
use crate::pack::version_converter::{
    pack_format_label_for_output, process_zip_timed_with, resolve_target_format,
    supported_target_versions, ConversionTiming, ProcessOptions,
};
use crate::progress::{CancelToken, ProgressCallback, ProgressEvent, TaskState};

/// 引擎配置。Phase 1 只包含资源目录；后续会扩展限额、临时目录、性能档位。
#[derive(Debug, Clone, Default)]
pub struct EngineConfig {
    /// 资源根目录（其下可有 `UImage/`）。`None` 时沿用核心的默认资源查找。
    pub resource_dir: Option<PathBuf>,
    /// 进程级日志开关；`None` 保持当前设置（默认开启）。
    pub logging: Option<bool>,
}

/// 目标版本。包装 `pack_format`，避免在外部 API 里继续传裸 `u32` / `1000`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    PackFormat(u32),
}

impl Target {
    /// 接受版本标签（`1.21.4`、`26.4`）、纯 pack_format（`34`）或 `bedrock`。
    pub fn parse(spec: &str) -> Result<Self, Error> {
        resolve_target_format(spec)
            .map(Target::PackFormat)
            .map_err(Error::InvalidTarget)
    }

    pub fn pack_format(self) -> u32 {
        match self {
            Target::PackFormat(format) => format,
        }
    }

    pub fn label(self) -> String {
        pack_format_label_for_output(self.pack_format()).to_string()
    }
}

impl From<u32> for Target {
    fn from(value: u32) -> Self {
        Self::PackFormat(value)
    }
}

/// 输出位置。Phase 1 沿用既有命名器：`Directory` 是输出目录，文件名由输入名与命名模板生成。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Output {
    /// 按默认规则决定输出目录与文件名。
    Auto,
    /// 输出到指定目录（ZIP，文件名由命名模板生成；同名追加序号）。
    Directory(PathBuf),
    /// 输出到精确的 ZIP 文件路径；文件已存在时拒绝覆盖。
    Zip(PathBuf),
    /// 输出到指定目录（解压文件夹，仅 Java 目标支持）。
    Folder(PathBuf),
}

/// 内容生成与物品定义开关。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct ContentOptions {
    pub generate_content: bool,
    pub convert_item_definitions: bool,
    pub convert_cit: bool,
    pub delete_cit: bool,
}

impl Default for ContentOptions {
    fn default() -> Self {
        Self {
            generate_content: true,
            convert_item_definitions: true,
            convert_cit: false,
            delete_cit: false,
        }
    }
}

/// 兼容 / 手术 / 破坏性开关。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompatOptions {
    pub fix_alpha_layers: bool,
    pub adapt_shaders: bool,
    pub delete_shaders: bool,
    pub run_gui_surgeon: bool,
}

impl Default for CompatOptions {
    fn default() -> Self {
        Self {
            fix_alpha_layers: false,
            adapt_shaders: true,
            delete_shaders: false,
            run_gui_surgeon: true,
        }
    }
}

/// 产物元数据开关。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct MetadataOptions {
    pub write_gen_metadata: bool,
}

impl Default for MetadataOptions {
    fn default() -> Self {
        Self {
            write_gen_metadata: true,
        }
    }
}

/// 转换选项。默认值与当前桌面应用 / CLI 的默认值一致。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct ConvertOptions {
    /// 输出命名模板（`[Ver]` / `[Name]` / `[Time]` / `[Date]`）；None 时读取用户配置。
    pub output_naming: Option<String>,
    pub content: ContentOptions,
    pub compat: CompatOptions,
    pub metadata: MetadataOptions,
}

/// 一次转换请求。
#[derive(Debug, Clone)]
pub struct ConvertRequest {
    pub source: PathBuf,
    pub target: Target,
    pub output: Output,
    pub options: ConvertOptions,
}

/// 探测结果。只读，不启动转换。
#[derive(Debug, Clone, Serialize)]
pub struct PackInfo {
    pub path: String,
    pub pack_format: Option<u32>,
    pub version_label: Option<String>,
    pub file_count: usize,
    pub shapes: Vec<String>,
    pub root_prefix: String,
    pub overlay_layers: usize,
    pub folding_dirs: usize,
    pub warnings: Vec<String>,
}

impl PackInfo {
    pub fn from_analysis(analysis: &PackAnalysis) -> Self {
        let version_label = analysis
            .pack_format
            .map(pack_format_label_for_output)
            .filter(|label| *label != "Unknown")
            .map(ToOwned::to_owned);
        let shapes = analysis
            .shapes
            .iter()
            .map(|shape| shape.as_str().to_string())
            .collect();

        Self {
            path: analysis.source.clone(),
            pack_format: analysis.pack_format,
            version_label,
            file_count: analysis.total_files,
            shapes,
            root_prefix: analysis.root_prefix.clone(),
            overlay_layers: analysis.layers.len().saturating_sub(1),
            folding_dirs: analysis.folding_dirs.len(),
            warnings: analysis.warnings.clone(),
        }
    }
}

/// 版本目录条目。
#[derive(Debug, Clone, Serialize)]
pub struct VersionInfo {
    pub label: String,
    pub pack_format: u32,
}

/// 只读计划预览：本次会派发的任务名顺序。不执行、不写盘。
#[derive(Debug, Clone, Serialize)]
pub struct PlanInfo {
    /// Java pack_format；Bedrock 源为 `1000`。
    pub source_format: u32,
    /// 用户请求的目标格式；Bedrock 目标为 `1000`。
    pub target_format: u32,
    /// Java 管线内的任务（Bedrock 源/目标以中间格式 104 进入）。
    pub tasks: Vec<String>,
    /// Java 管线之外的 Bedrock 边任务名，按执行顺序。
    pub edges: Vec<String>,
}

/// 转换结果。Phase 1 包含输出路径、目标信息与完整计时；任务级报告后续补齐。
#[derive(Debug, Clone, Serialize)]
pub struct ConvertReport {
    pub target_format: u32,
    pub target_label: String,
    pub output: PathBuf,
    pub timing: ConversionTiming,
    pub generator_version: String,
    pub generator_build: String,
}

/// 批量转换请求（按顺序执行；取消时保留已完成的部分结果）。
#[derive(Debug, Clone, Default)]
pub struct BatchRequest {
    pub requests: Vec<ConvertRequest>,
}

/// 批量转换结果。
#[derive(Debug, Clone, Serialize)]
pub struct BatchReport {
    pub reports: Vec<ConvertReport>,
    pub cancelled: bool,
}

/// 核心库错误。
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Error {
    InvalidTarget(String),
    Probe(String),
    Conversion(String),
    Cancelled,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidTarget(msg) => write!(f, "invalid target: {msg}"),
            Error::Probe(msg) => write!(f, "probe failed: {msg}"),
            Error::Conversion(msg) => write!(f, "conversion failed: {msg}"),
            Error::Cancelled => f.write_str("conversion cancelled"),
        }
    }
}

impl std::error::Error for Error {}

/// 转换引擎句柄。相对轻量，可在同一进程内创建多个实例。
#[derive(Debug, Clone, Default)]
pub struct Engine {
    config: EngineConfig,
}

impl Engine {
    pub fn new(config: EngineConfig) -> Result<Self, Error> {
        if let Some(enabled) = config.logging {
            crate::logger::set_logging_enabled(enabled);
        }
        if let Some(root) = &config.resource_dir {
            let uimage = if root.join("UImage").is_dir() {
                root.join("UImage")
            } else {
                root.clone()
            };
            if uimage.is_dir() {
                crate::resource_resolver::register_resource("UImage", &uimage);
            }
        }
        Ok(Self { config })
    }

    pub fn config(&self) -> &EngineConfig {
        &self.config
    }

    /// 可转换的目标版本目录。
    pub fn versions(&self) -> Vec<VersionInfo> {
        supported_target_versions()
            .into_iter()
            .map(|(label, pack_format)| VersionInfo {
                label: label.to_string(),
                pack_format,
            })
            .collect()
    }

    /// 读取包结构、版本和特征，不启动转换。
    pub fn probe(&self, source: impl AsRef<Path>) -> Result<PackInfo, Error> {
        let analysis = self.analyze(source)?;
        Ok(PackInfo::from_analysis(&analysis))
    }

    /// 只读结构分析。
    pub fn analyze(&self, source: impl AsRef<Path>) -> Result<PackAnalysis, Error> {
        let source = source.as_ref();
        let result = if source.is_dir() {
            analyze_dir(source)
        } else {
            analyze_zip(source)
        };
        result.map_err(Error::Probe)
    }

    /// 只读计划预览：返回本次会派发的任务名（含开关过滤与条件注入）。
    ///
    /// 目前仅支持 Java 源 / Java 目标；Bedrock 的源转换与目标边任务需要额外
    /// 预处理，暂不在此预览。
    pub fn plan(&self, request: &ConvertRequest) -> Result<PlanInfo, Error> {
        let source_is_bedrock = is_bedrock_source(&request.source);
        let source_format = if source_is_bedrock {
            1000
        } else {
            self.analyze(&request.source)?
                .pack_format
                .ok_or_else(|| {
                    Error::Probe(
                        "source pack_format is unknown; cannot plan".to_string(),
                    )
                })?
        };
        let target_format = request.target.pack_format();
        // Bedrock 源先 b2j 到 Java 104；Bedrock 目标后走 j2b（中间态同样是 104）。
        let java_source = if source_is_bedrock { 104 } else { source_format };
        let java_target = if target_format == 1000 { 104 } else { target_format };
        let mut edges = Vec::new();
        if source_is_bedrock {
            edges.push("bedrock_bedrock_to_java".to_string());
        }
        if target_format == 1000 {
            edges.push("bedrock_java_to_bedrock".to_string());
        }

        let mut opts = crate::native_run::MixedRunOptions::default();
        opts.source_version = java_source;
        opts.target_version = java_target;
        opts.run_gui_surgeon = request.options.compat.run_gui_surgeon;
        opts.fix_alpha_layers = request.options.compat.fix_alpha_layers;
        opts.adapt_shaders = request.options.compat.adapt_shaders;
        opts.delete_shaders = request.options.compat.delete_shaders;
        opts.convert_item_definitions = request.options.content.convert_item_definitions;
        opts.convert_cit = request.options.content.convert_cit;
        opts.delete_cit = request.options.content.delete_cit;
        opts.generate_content = request.options.content.generate_content;
        opts.native = crate::native_run::NativeSwitches::all();
        let tasks = crate::native_run::plan_tasks(&opts).map_err(|e| Error::Probe(e.to_string()))?;
        Ok(PlanInfo {
            source_format,
            target_format,
            tasks,
            edges,
        })
    }

    /// 执行一次转换（不订阅进度、不取消）。
    pub fn convert(&self, request: &ConvertRequest) -> Result<ConvertReport, Error> {
        self.convert_with(request, None, None)
    }

    /// 执行一次转换，支持进度与协作式取消。
    pub fn convert_with(
        &self,
        request: &ConvertRequest,
        progress: Option<&ProgressCallback>,
        cancel: Option<&CancelToken>,
    ) -> Result<ConvertReport, Error> {
        let options = self.build_process_options(request, progress, cancel)?;
        let source = path_str(&request.source)?;
        if let Some(progress) = progress {
            progress.emit(ProgressEvent::Started { total_packs: 1 });
            progress.emit(ProgressEvent::PackStarted {
                index: 0,
                source: request.source.clone(),
            });
        }

        let result = process_zip_timed_with(&source, &options);
        let report = match result {
            Ok((output, timing)) => self.build_report(request, output, timing),
            Err(error) => {
                let cancelled = cancel.is_some_and(|token| token.is_cancelled());
                if let Some(progress) = progress {
                    progress.emit(ProgressEvent::PackFinished { index: 0, ok: false });
                    progress.emit(ProgressEvent::Finished);
                }
                return Err(if cancelled {
                    Error::Cancelled
                } else {
                    Error::Conversion(error)
                });
            }
        };

        if let Some(progress) = progress {
            progress.emit(ProgressEvent::PackFinished { index: 0, ok: true });
            progress.emit(ProgressEvent::Finished);
        }
        Ok(report)
    }

    /// 按顺序转换多个包；取消时返回已经完成的部分结果，`cancelled = true`。
    pub fn convert_batch(
        &self,
        batch: &BatchRequest,
        progress: Option<&ProgressCallback>,
        cancel: Option<&CancelToken>,
    ) -> Result<BatchReport, Error> {
        if let Some(progress) = progress {
            progress.emit(ProgressEvent::Started {
                total_packs: batch.requests.len(),
            });
        }
        let mut reports = Vec::new();
        let mut cancelled = false;

        for (index, request) in batch.requests.iter().enumerate() {
            if cancel.is_some_and(|token| token.is_cancelled()) {
                cancelled = true;
                break;
            }
            let source = path_str(&request.source)?;
            let options = match self.build_process_options(request, progress, cancel) {
                Ok(options) => options,
                Err(error) => {
                    if let Some(progress) = progress {
                        progress.emit(ProgressEvent::PackFinished { index, ok: false });
                        progress.emit(ProgressEvent::Finished);
                    }
                    return Err(error);
                }
            };
            if let Some(progress) = progress {
                progress.emit(ProgressEvent::PackStarted {
                    index,
                    source: request.source.clone(),
                });
            }

            match process_zip_timed_with(&source, &options) {
                Ok((output, timing)) => {
                    reports.push(self.build_report(request, output, timing));
                    if let Some(progress) = progress {
                        progress.emit(ProgressEvent::PackFinished { index, ok: true });
                    }
                }
                Err(error) => {
                    let cancelled_here = cancel.is_some_and(|token| token.is_cancelled());
                    if let Some(progress) = progress {
                        progress.emit(ProgressEvent::PackFinished { index, ok: false });
                    }
                    if cancelled_here {
                        cancelled = true;
                        break;
                    }
                    if let Some(progress) = progress {
                        progress.emit(ProgressEvent::Finished);
                    }
                    return Err(Error::Conversion(error));
                }
            }
        }

        if let Some(progress) = progress {
            progress.emit(ProgressEvent::Finished);
        }
        Ok(BatchReport { reports, cancelled })
    }

    fn build_process_options(
        &self,
        request: &ConvertRequest,
        progress: Option<&ProgressCallback>,
        cancel: Option<&CancelToken>,
    ) -> Result<ProcessOptions, Error> {
        let (output_dir_override, folder_output, explicit_zip_output) = match &request.output {
            Output::Auto => (None, false, None),
            Output::Directory(dir) => (Some(path_str(dir)?), false, None),
            Output::Zip(path) => (None, false, Some(path.clone())),
            Output::Folder(dir) => (Some(path_str(dir)?), true, None),
        };
        let opts = &request.options;
        Ok(ProcessOptions {
            target_format: request.target.pack_format(),
            parent_folder_path: None,
            output_dir_override,
            output_naming: request.options.output_naming.clone(),
            fix_alpha_layers: opts.compat.fix_alpha_layers,
            adapt_shaders: opts.compat.adapt_shaders,
            run_gui_surgeon: opts.compat.run_gui_surgeon,
            delete_shaders: opts.compat.delete_shaders,
            convert_item_definitions: opts.content.convert_item_definitions,
            convert_cit: opts.content.convert_cit,
            delete_cit: opts.content.delete_cit,
            generate_content: opts.content.generate_content,
            write_gen_metadata: opts.metadata.write_gen_metadata,
            folder_output,
            explicit_zip_output,
            progress: progress.cloned(),
            cancel: cancel.cloned(),
        })
    }

    fn build_report(
        &self,
        request: &ConvertRequest,
        output: String,
        timing: ConversionTiming,
    ) -> ConvertReport {
        ConvertReport {
            target_format: request.target.pack_format(),
            target_label: request.target.label(),
            output: PathBuf::from(output),
            timing,
            generator_version: crate::gen_metadata::generator_version(),
            generator_build: crate::gen_metadata::generator_build(),
        }
    }
}

fn is_bedrock_source(path: &Path) -> bool {
    if path.is_dir() {
        return crate::bedrock_convert::is_bedrock_resource_pack(path);
    }
    zip_is_bedrock_resource_pack(path)
}

fn zip_is_bedrock_resource_pack(path: &Path) -> bool {
    let Ok(file) = std::fs::File::open(path) else {
        return false;
    };
    let Ok(mut archive) = zip::ZipArchive::new(file) else {
        return false;
    };
    for index in 0..archive.len() {
        let Ok(mut entry) = archive.by_index(index) else {
            continue;
        };
        let name = entry.name().to_string();
        if !name.ends_with("manifest.json") || name.matches('/').count() > 1 {
            continue;
        }
        let mut text = String::new();
        if entry.read_to_string(&mut text).is_err() {
            continue;
        }
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        let is_resource_pack = value
            .get("modules")
            .and_then(|modules| modules.as_array())
            .map(|modules| {
                modules.iter().any(|module| {
                    module.get("type").and_then(|kind| kind.as_str()) == Some("resources")
                })
            })
            .unwrap_or(false);
        if is_resource_pack {
            return true;
        }
    }
    false
}

fn path_str(path: &Path) -> Result<String, Error> {
    path.to_str()
        .map(ToOwned::to_owned)
        .ok_or_else(|| Error::Conversion(format!("path is not valid UTF-8: {}", path.display())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn tiny_pack(dir: &Path) -> PathBuf {
        let zip_path = dir.join("facade-tiny.zip");
        let file = std::fs::File::create(&zip_path).expect("create zip");
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::FileOptions::default();
        zip.start_file("pack.mcmeta", opts).expect("start");
        zip.write_all(br#"{"pack":{"pack_format":34,"description":"facade test"}}"#)
            .expect("write mcmeta");
        zip.start_file("pack.png", opts).expect("start");
        let png = {
            let img = image::RgbaImage::from_pixel(16, 16, image::Rgba([200, 40, 40, 255]));
            let mut buf = std::io::Cursor::new(Vec::new());
            image::DynamicImage::ImageRgba8(img)
                .write_to(&mut buf, image::ImageFormat::Png)
                .expect("encode png");
            buf.into_inner()
        };
        zip.write_all(&png).expect("write png");
        zip.finish().expect("finish");
        zip_path
    }

    #[test]
    fn facade_probes_and_converts_to_a_directory() {
        let dir = tempfile::tempdir().expect("tempdir");
        let zip_path = tiny_pack(dir.path());
        let engine = Engine::new(EngineConfig::default()).expect("engine");

        let info = engine.probe(&zip_path).expect("probe");
        assert_eq!(info.pack_format, Some(34));
        assert_eq!(info.file_count, 2);
        assert!(info.version_label.is_some());

        let out_dir = dir.path().join("out");
        let request = ConvertRequest {
            source: zip_path,
            target: Target::parse("1.21").expect("target"),
            output: Output::Directory(out_dir.clone()),
            options: ConvertOptions::default(),
        };
        let plan = engine.plan(&request).expect("plan");
        assert_eq!(plan.source_format, 34);
        assert_eq!(plan.target_format, 34);
        assert!(plan.tasks.iter().any(|task| task == "fix_mislabeled_textures"));
        let report = engine.convert(&request).expect("convert");
        assert_eq!(report.target_format, 34);
        assert!(report.output.starts_with(&out_dir));
        assert!(report.output.is_file(), "output missing: {}", report.output.display());
    }

    #[test]
    fn facade_output_naming_override_is_honoured() {
        let dir = tempfile::tempdir().expect("tempdir");
        let zip_path = tiny_pack(dir.path());
        let engine = Engine::new(EngineConfig::default()).expect("engine");
        let out_dir = dir.path().join("named-out");
        let mut options = ConvertOptions::default();
        options.output_naming = Some("[Name]-named".to_string());
        let report = engine
            .convert(&ConvertRequest {
                source: zip_path,
                target: Target::parse("1.21").expect("target"),
                output: Output::Directory(out_dir),
                options,
            })
            .expect("convert");
        assert_eq!(
            report.output.file_name().and_then(|name| name.to_str()),
            Some("facade-tiny-named.zip")
        );
    }

    #[test]
    fn facade_plans_bedrock_target_and_source_edges() {
        let dir = tempfile::tempdir().expect("tempdir");
        let zip_path = tiny_pack(dir.path());
        let engine = Engine::new(EngineConfig::default()).expect("engine");

        let to_bedrock = engine
            .plan(&ConvertRequest {
                source: zip_path,
                target: Target::parse("bedrock").expect("bedrock target"),
                output: Output::Auto,
                options: ConvertOptions::default(),
            })
            .expect("plan to bedrock");
        assert_eq!(to_bedrock.target_format, 1000);
        assert!(to_bedrock
            .edges
            .iter()
            .any(|edge| edge == "bedrock_java_to_bedrock"));

        let bedrock_zip = dir.path().join("bedrock-source.zip");
        let file = std::fs::File::create(&bedrock_zip).expect("create zip");
        let mut zip = zip::ZipWriter::new(file);
        zip.start_file("manifest.json", zip::write::FileOptions::default())
            .expect("start");
        zip.write_all(
            br#"{"format_version":2,"modules":[{"type":"resources","uuid":"00000000-0000-0000-0000-000000000000"}]}"#,
        )
        .expect("write manifest");
        zip.finish().expect("finish");

        let from_bedrock = engine
            .plan(&ConvertRequest {
                source: bedrock_zip,
                target: Target::parse("1.21").expect("java target"),
                output: Output::Auto,
                options: ConvertOptions::default(),
            })
            .expect("plan from bedrock");
        assert_eq!(from_bedrock.source_format, 1000);
        assert!(from_bedrock
            .edges
            .iter()
            .any(|edge| edge == "bedrock_bedrock_to_java"));
    }

    #[test]
    fn facade_supports_exact_zip_output_progress_and_batch() {
        use std::sync::{Arc, Mutex};

        let dir = tempfile::tempdir().expect("tempdir");
        let zip_path = tiny_pack(dir.path());
        let engine = Engine::new(EngineConfig::default()).expect("engine");
        let events = Arc::new(Mutex::new(Vec::<ProgressEvent>::new()));
        let sink = events.clone();
        let progress = ProgressCallback::new(move |event| {
            sink.lock().expect("events lock").push(event);
        });

        let out = dir.path().join("exact.zip");
        let report = engine
            .convert_with(
                &ConvertRequest {
                    source: zip_path.clone(),
                    target: Target::parse("1.21").expect("target"),
                    output: Output::Zip(out.clone()),
                    options: ConvertOptions::default(),
                },
                Some(&progress),
                None,
            )
            .expect("convert");
        assert_eq!(report.output, out);
        assert!(out.is_file());
        {
            let events = events.lock().expect("events lock");
            assert!(events.iter().any(|event| matches!(event, ProgressEvent::Started { total_packs: 1 })));
            assert!(events.iter().any(|event| matches!(event, ProgressEvent::PackStarted { index: 0, .. })));
            assert!(events.iter().any(|event| matches!(event, ProgressEvent::Phase { .. })));
            assert!(events.iter().any(|event| matches!(event, ProgressEvent::Task { .. })));
            assert!(events.iter().any(|event| matches!(event, ProgressEvent::PackFinished { index: 0, ok: true })));
            assert!(events.iter().any(|event| matches!(event, ProgressEvent::Finished)));
        }

        let out2 = dir.path().join("batch-2.zip");
        let batch = BatchRequest {
            requests: vec![
                ConvertRequest {
                    source: zip_path.clone(),
                    target: Target::parse("1.21").expect("target"),
                    output: Output::Zip(dir.path().join("batch-1.zip")),
                    options: ConvertOptions::default(),
                },
                ConvertRequest {
                    source: zip_path,
                    target: Target::parse("1.21").expect("target"),
                    output: Output::Zip(out2.clone()),
                    options: ConvertOptions::default(),
                },
            ],
        };
        let batch_report = engine.convert_batch(&batch, None, None).expect("batch");
        assert_eq!(batch_report.reports.len(), 2);
        assert!(!batch_report.cancelled);
        assert!(out2.is_file());
    }

    #[test]
    fn facade_cancels_between_tasks() {
        let dir = tempfile::tempdir().expect("tempdir");
        let zip_path = tiny_pack(dir.path());
        let engine = Engine::new(EngineConfig::default()).expect("engine");
        let cancel = CancelToken::new();
        let token = cancel.clone();
        let progress = ProgressCallback::new(move |event| {
            if matches!(
                event,
                ProgressEvent::Task {
                    state: TaskState::Started,
                    ..
                }
            ) {
                token.cancel();
            }
        });
        let out = dir.path().join("mid-cancel.zip");
        let result = engine.convert_with(
            &ConvertRequest {
                source: zip_path,
                target: Target::parse("1.21").expect("target"),
                output: Output::Zip(out.clone()),
                options: ConvertOptions::default(),
            },
            Some(&progress),
            Some(&cancel),
        );
        assert!(matches!(result, Err(Error::Cancelled)));
        assert!(!out.exists());
    }

    #[test]
    fn facade_honours_a_pre_cancelled_token() {
        let dir = tempfile::tempdir().expect("tempdir");
        let zip_path = tiny_pack(dir.path());
        let engine = Engine::new(EngineConfig::default()).expect("engine");
        let cancel = CancelToken::new();
        cancel.cancel();
        let result = engine.convert_with(
            &ConvertRequest {
                source: zip_path,
                target: Target::parse("1.21").expect("target"),
                output: Output::Zip(dir.path().join("cancelled.zip")),
                options: ConvertOptions::default(),
            },
            None,
            Some(&cancel),
        );
        assert!(matches!(result, Err(Error::Cancelled)));
        assert!(!dir.path().join("cancelled.zip").exists());
    }
}
