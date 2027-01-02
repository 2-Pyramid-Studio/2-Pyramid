use std::cmp::Ordering as CmpOrdering;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
#[cfg(not(feature = "store"))]
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use reqwest::header::{ACCEPT, USER_AGENT};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::commands::{read_config_file, write_config_file};

// ── Data structures ──────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetInfo {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
    pub content_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub version: String,
    pub name: String,
    pub body: String,
    pub published_at: String,
    pub html_url: String,
    pub assets: Vec<AssetInfo>,
    pub priority: UpdatePriority,
    pub is_prerelease: bool,
    pub policy: Option<UpdatePolicy>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum UpdatePriority {
    #[serde(rename = "safe")]
    Safe,
    #[serde(rename = "optional")]
    Optional,
    #[serde(rename = "important")]
    Important,
}

impl UpdatePriority {
    /// 数值越大越强。规则只能升级优先级，不能让 tag 的 Safe 被较弱策略降级。
    fn severity(self) -> u8 {
        match self {
            UpdatePriority::Optional => 0,
            UpdatePriority::Important => 1,
            UpdatePriority::Safe => 2,
        }
    }
}

/// `update-policy.json` —— 随 Release 发布的机器可读更新策略。
///
/// 旧客户端不认识这个额外资产，会直接忽略它并按旧 tag 规则把发布当普通更新；
/// 新客户端读取后可在 `optional` / `important` / `safe` 之间表达维护者意图。
/// 格式非法、下载失败、版本超出 `appliesBelow` 时都退回旧解析结果，不影响可用性。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePolicy {
    pub schema: u32,
    pub level: UpdatePriority,
    #[serde(default)]
    pub applies_below: Option<String>,
    #[serde(default)]
    pub title: BTreeMap<String, String>,
    #[serde(default)]
    pub message: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub has_update: bool,
    pub current_version: String,
    /// major / minor / patch / none —— 前端用来标注「值得更新」的程度
    pub bump_kind: String,
    pub latest: Option<ReleaseInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub downloaded: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UpdateDownloadSource {
    Auto,
    Accelerator,
    Github,
}

impl Default for UpdateDownloadSource {
    fn default() -> Self {
        Self::Auto
    }
}

impl UpdateDownloadSource {
    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(Self::Auto),
            "accelerator" => Some(Self::Accelerator),
            "github" => Some(Self::Github),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Accelerator => "accelerator",
            Self::Github => "github",
        }
    }
}

/// 一次实际下载所使用的线路。`Auto` 是策略，不会出现在事件里。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DownloadRoute {
    Accelerator,
    Github,
}

impl DownloadRoute {
    fn label(self) -> &'static str {
        match self {
            Self::Accelerator => "dl.2pyr.win",
            Self::Github => "GitHub direct",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct DownloadSourceEvent {
    source: DownloadRoute,
    /// 仅自动模式可能为 true：首选加速节点失败后，这一轮改用 GitHub 直连。
    fallback: bool,
}

// ── 结构化错误 ───────────────────────────────────────────────
//
// 为什么不再用 `String` 当错误类型 —— 两个理由，都不是「代码整洁」：
//
// ① 界面要把失败归到用户**能据此决定要不要重试**的原因上（断网 / 超时 /
//    服务器拒绝 / 磁盘写不进去 / 校验不通过）。原来是
//    `"Download failed: error sending request for url (…)"` 这种英文技术串
//    直接铺在界面上，用户读到的只有一个「失败」。
// ② 「拿不到 .sha256 时允许用户显式跳过校验」是一条**安全边界**，需要一个
//    机器可判的标记。哈希**确实对不上**绝不能和「校验文件缺失」共用一条
//    回退分支 —— 靠匹配错误字符串里的中文关键词来区分，等于把边界写成注释。
//
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UpdateErrorKind {
    /// 连不上：DNS 失败 / 断网 / 连接被重置 / 传输中途断流
    Network,
    /// 超时（请求或读取）
    Timeout,
    /// 服务器返回非 2xx：403 / 404 / 429 / 5xx
    Http,
    /// 本地写盘失败：临时目录不可写、磁盘满、文件被占用
    Disk,
    /// release 里根本没有 `.sha256` 资产
    ShaMissing,
    /// `.sha256` 存在，但下载/读取/解析失败
    ShaUnreachable,
    /// 哈希**确实对不上** —— 比缺失更强的信号
    ShaMismatch,
    /// 找不到可下载的安装包资产
    Asset,
    /// 白名单 / 命名规范没通过，主动拒绝（安全决定，不是故障）
    Blocked,
    /// 已有下载在跑，拒绝并发
    Busy,
    /// 用户取消
    Cancelled,
    /// 拉起安装器失败
    Install,
    /// 其它（兜底，界面用通用措辞）
    Other,
}

impl UpdateErrorKind {
    /// 机器可判的「这条失败能否被用户显式跳过校验」。
    ///
    /// 只有「拿不到校验文件」这两种放行，理由：
    ///     挂在 CDN 上取不到），安装包本身仍然过了域名白名单与文件名规范；
    ///   · 哈希**不匹配**则意味着落盘的字节和发布出来的不是同一份 —— 可能是
    ///     传输损坏，也可能被替换。此时放行等于把完整性校验整个作废，
    ///     正确的补救是**重新下载**，不是绕过去。
    ///
    /// 抽成函数而不是散在调用点，是为了能被单测钉死（见文件末尾
    /// `sha_skip_only_for_missing_or_unreachable`）：以后有人想在这里加一类，
    /// 测试会先报出来。
    fn allows_unverified_sha256(self) -> bool {
        matches!(self, UpdateErrorKind::ShaMissing | UpdateErrorKind::ShaUnreachable)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateError {
    pub kind: UpdateErrorKind,
    pub detail: String,
}

impl UpdateError {
    fn new(kind: UpdateErrorKind, detail: impl Into<String>) -> Self {
        Self { kind, detail: detail.into() }
    }

    /// reqwest 错误的归类。`stage` 说明失败发生在哪一步（拉 release / 下载
    /// 安装包 / 拉校验文件）—— 三个请求的失败信息长得几乎一样，没有这个前缀，
    /// 日志里分不清是哪一个挂了。
    fn from_reqwest(stage: &str, e: reqwest::Error) -> Self {
        let kind = if e.is_timeout() {
            UpdateErrorKind::Timeout
        } else if e.is_connect() || e.is_body() || e.is_decode() {
            // is_connect：DNS / 拒绝连接 / TLS 握手 —— 用户侧看到的都是「连不上」；
            // is_body / is_decode：连接建立后中途断流。不必再细分，detail 里有原文。
            UpdateErrorKind::Network
        } else {
            UpdateErrorKind::Other
        };
        Self::new(kind, format!("[{}] {}", stage, e))
    }

    /// HTTP 非 2xx。状态码必须进 detail：403/429 是限流、404 是资产没了、
    /// 5xx 是对端故障，三者该给的建议完全不同，不能在界面上一句带过。
    fn from_status(stage: &str, status: reqwest::StatusCode, url: &str) -> Self {
        Self::new(
            UpdateErrorKind::Http,
            format!("[{}] HTTP {} — {}", stage, status.as_u16(), url),
        )
    }
}

// ── 下载互斥与取消 ───────────────────────────────────────────
//
// 互斥为什么必须在后端：界面上的「重试」是关掉页面再点一次，两次点击之间
// 完全可能有两个下载在跑（切页后按钮就是可用的）。两路写**同一个**临时文件，
// 互相覆盖 —— 最后算出的哈希两边都对不上，而用户看到的是「校验失败」，
// 于是被怀疑的是发布者。前端禁用按钮只是体验，不是防线。
static DOWNLOADING: AtomicBool = AtomicBool::new(false);
/// 取消标记。只在一轮下载的生命周期里有效，由 `DownloadGuard` 负责复位。
static CANCEL_REQUESTED: AtomicBool = AtomicBool::new(false);

/// RAII 守卫：成功 / 失败 / 提前 return 都会复位标记。
/// 手写 `store(false)` 的每个返回点迟早漏一个，漏掉就是「以后再也下不了」。
struct DownloadGuard;

impl DownloadGuard {
    fn acquire() -> Result<Self, UpdateError> {
        match DOWNLOADING.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => {
                // 新一轮下载从「未取消」开始：上一轮的取消标记不能泄漏进来
                CANCEL_REQUESTED.store(false, Ordering::SeqCst);
                Ok(Self)
            }
            Err(_) => Err(UpdateError::new(
                UpdateErrorKind::Busy,
                "已有一个下载在进行中，拒绝并发下载",
            )),
        }
    }
}

impl Drop for DownloadGuard {
    fn drop(&mut self) {
        CANCEL_REQUESTED.store(false, Ordering::SeqCst);
        DOWNLOADING.store(false, Ordering::SeqCst);
    }
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    name: String,
    body: String,
    prerelease: bool,
    published_at: String,
    html_url: String,
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
    content_type: String,
}

// ── Tag parsing ──────────────────────────────────────────────

/// Tags: `Safe-2.0.2` (force-install), `Stable-2.0.2` (stable),
/// `UnStable-2.0.2` / `Beta-2.0.2` (test/beta), plain `v2.0.1`.
fn parse_tag(tag: &str) -> (String, UpdatePriority) {
    let tag = tag.trim();
    if let Some(rest) = tag.strip_prefix("Safe-") {
        (rest.to_string(), UpdatePriority::Safe)
    } else if let Some(rest) = tag.strip_prefix("Stable-")
        .or_else(|| tag.strip_prefix("UnStable-"))
        .or_else(|| tag.strip_prefix("Beta-"))
    {
        (rest.to_string(), UpdatePriority::Optional)
    } else {
        (strip_v(tag), UpdatePriority::Optional)
    }
}

/// 测试版 tag：`UnStable-*` / `Beta-*`（不区分大小写）。
/// 只进入「测试版」更新通道；稳定通道忽略。
fn is_test_tag(tag: &str) -> bool {
    let lower = tag.trim().to_ascii_lowercase();
    lower.starts_with("unstable-") || lower.starts_with("beta-")
}

fn strip_v(s: &str) -> String {
    s.strip_prefix('v').unwrap_or(s).to_string()
}

// ── Version comparison (SemVer 2.0.0) ───────────────────────
//
// 新协议：完整 SemVer precedence（beta.2 < beta.10 < 同核心正式版）。
// 旧协议兼容：仍接受 `v2.1.5`、缺省 minor/patch 的 `2.2`、以及旧 tag 前缀。
// `parse_tag` 的旧前缀解析保持原样；这里只升级版本本身的排序能力。

#[derive(Debug, Clone, PartialEq, Eq)]
enum PreReleaseIdentifier {
    Numeric(String),
    Alpha(String),
}

/// 完整 SemVer。build metadata（`+meta`）按规范不参与优先级，因此不存储。
#[derive(Debug, Clone, PartialEq, Eq)]
struct SemVer {
    major: u32,
    minor: u32,
    patch: u32,
    pre: Vec<PreReleaseIdentifier>,
}

impl SemVer {
    fn is_prerelease(&self) -> bool {
        !self.pre.is_empty()
    }
}

fn cmp_pre_identifier(a: &PreReleaseIdentifier, b: &PreReleaseIdentifier) -> CmpOrdering {
    match (a, b) {
        // 已去掉数字标识符前导零；先比位数再按字典序就是任意精度数值比较。
        (PreReleaseIdentifier::Numeric(x), PreReleaseIdentifier::Numeric(y)) => {
            x.len().cmp(&y.len()).then_with(|| x.as_bytes().cmp(y.as_bytes()))
        }
        // SemVer: 数字标识符永远低于带字母的标识符。
        (PreReleaseIdentifier::Numeric(_), PreReleaseIdentifier::Alpha(_)) => CmpOrdering::Less,
        (PreReleaseIdentifier::Alpha(_), PreReleaseIdentifier::Numeric(_)) => CmpOrdering::Greater,
        (PreReleaseIdentifier::Alpha(x), PreReleaseIdentifier::Alpha(y)) => {
            x.as_bytes().cmp(y.as_bytes())
        }
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> CmpOrdering {
        self.major
            .cmp(&other.major)
            .then_with(|| self.minor.cmp(&other.minor))
            .then_with(|| self.patch.cmp(&other.patch))
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                // 无 prerelease 的正式版高于同核心任何预发布版。
                (true, true) => CmpOrdering::Equal,
                (true, false) => CmpOrdering::Greater,
                (false, true) => CmpOrdering::Less,
                (false, false) => {
                    for (left, right) in self.pre.iter().zip(other.pre.iter()) {
                        let ord = cmp_pre_identifier(left, right);
                        if ord != CmpOrdering::Equal {
                            return ord;
                        }
                    }
                    self.pre.len().cmp(&other.pre.len())
                }
            })
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<CmpOrdering> {
        Some(self.cmp(other))
    }
}

fn parse_core_number(s: &str) -> Option<u32> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<u32>().ok()
}

fn valid_prerelease_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn valid_build_metadata(s: &str) -> bool {
    !s.is_empty() && s.split('.').all(valid_prerelease_id)
}

fn parse_semver(s: &str) -> Option<SemVer> {
    let s = s.trim();
    let s = s.strip_prefix('v').or_else(|| s.strip_prefix('V')).unwrap_or(s);

    // build metadata 先剥离并校验；不参与比较。
    let (without_build, build) = match s.split_once('+') {
        Some((head, tail)) => (head, Some(tail)),
        None => (s, None),
    };
    if let Some(build) = build {
        if !valid_build_metadata(build) {
            return None;
        }
    }

    let (core, pre_raw) = match without_build.split_once('-') {
        Some((head, tail)) => (head, Some(tail)),
        None => (without_build, None),
    };
    // 旧版本解析兼容：允许省略 minor / patch（`2.2` → `2.2.0`）。
    let mut parts = core.split('.');
    let major = parse_core_number(parts.next()?)?;
    let minor = match parts.next() {
        Some(p) => parse_core_number(p)?,
        None => 0,
    };
    let patch = match parts.next() {
        Some(p) => parse_core_number(p)?,
        None => 0,
    };
    if parts.next().is_some() {
        return None;
    }

    let pre = match pre_raw {
        None => Vec::new(),
        Some(raw) => {
            if raw.is_empty() {
                return None;
            }
            raw.split('.')
                .map(|id| {
                    if !valid_prerelease_id(id) {
                        return None;
                    }
                    if id.bytes().all(|b| b.is_ascii_digit()) {
                        // 宽松接受前导零，但按数值比较；`000` 归一为 `0`。
                        let trimmed = id.trim_start_matches('0');
                        let normalized = if trimmed.is_empty() { "0" } else { trimmed };
                        Some(PreReleaseIdentifier::Numeric(normalized.to_string()))
                    } else {
                        Some(PreReleaseIdentifier::Alpha(id.to_string()))
                    }
                })
                .collect::<Option<Vec<_>>>()?
        }
    };

    Some(SemVer {
        major,
        minor,
        patch,
        pre,
    })
}

/// 更新级别：按 major / minor / patch 首个升高位判定。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum VersionBump {
    None,
    Prerelease,
    Patch,
    Minor,
    Major,
}

impl VersionBump {
    fn as_str(self) -> &'static str {
        match self {
            VersionBump::None => "none",
            VersionBump::Prerelease => "prerelease",
            VersionBump::Patch => "patch",
            VersionBump::Minor => "minor",
            VersionBump::Major => "major",
        }
    }
}

/// 比较 `a` 是否严格大于 `b`（按完整 SemVer precedence）。
/// 解析失败时回退到宽松逐段数字比较，避免脏 tag 直接卡死更新。
fn version_greater(a: &str, b: &str) -> bool {
    match (parse_semver(a), parse_semver(b)) {
        (Some(pa), Some(pb)) => pa > pb,
        _ => {
            let pa: Vec<u32> = a.split('.').filter_map(|s| s.parse().ok()).collect();
            let pb: Vec<u32> = b.split('.').filter_map(|s| s.parse().ok()).collect();
            let len = pa.len().max(pb.len());
            for i in 0..len {
                let va = pa.get(i).copied().unwrap_or(0);
                let vb = pb.get(i).copied().unwrap_or(0);
                if va > vb {
                    return true;
                }
                if va < vb {
                    return false;
                }
            }
            false
        }
    }
}

/// 判断 `latest` 相对 `current` 的更新级别。
/// 同核心但 prerelease 提升（beta.1 → beta.2 / beta → 正式版）归类为 Prerelease。
/// 无法解析时：若 `latest > current` 则按 Minor 保守估计。
fn version_bump(current: &str, latest: &str) -> VersionBump {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(c), Some(l)) => {
            if l <= c {
                VersionBump::None
            } else if l.major > c.major {
                VersionBump::Major
            } else if l.minor > c.minor {
                VersionBump::Minor
            } else if l.patch > c.patch {
                VersionBump::Patch
            } else {
                VersionBump::Prerelease
            }
        }
        _ => {
            if version_greater(latest, current) {
                VersionBump::Minor
            } else {
                VersionBump::None
            }
        }
    }
}

// ── GitHub API (async) ──────────────────────────────────────

// 版本元数据：**始终来自官方 GitHub Releases API**。资产下载线路由
// `UpdateDownloadSource` 管理（自动 / 加速节点 / GitHub 直连），不走这里。
//
// 历史上的国内镜像 `cdn.5eggpack.top` 已彻底移除（2026-10：镜像作者停止维护），
// 配置文件里遗留的 `update_source` 字段会被忽略；当前没有自动测速。
const GITHUB_API: &str = "https://api.github.com/repos/2-Pyramid-Studio/2-Pyramid/releases";

async fn fetch_releases() -> Result<Vec<GitHubRelease>, UpdateError> {
    let client = reqwest::Client::new();
    let resp = client
        .get(GITHUB_API)
        .query(&[("per_page", "30")])
        .header(USER_AGENT, "2-Pyramid-Updater/2.0")
        .header(ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| UpdateError::from_reqwest("fetch releases", e))?;

    if !resp.status().is_success() {
        return Err(UpdateError::from_status("fetch releases", resp.status(), GITHUB_API));
    }

    resp.json::<Vec<GitHubRelease>>()
        .await
        .map_err(|e| UpdateError::from_reqwest("parse releases", e))
}

const UPDATE_POLICY_ASSET: &str = "update-policy.json";
const UPDATE_POLICY_SCHEMA: u32 = 1;
const UPDATE_POLICY_MAX_BYTES: usize = 16 * 1024;
const ACCELERATOR_RELEASE_PREFIX: &str =
    "https://dl.2pyr.win/releases/download/";
const OFFICIAL_RELEASE_PREFIX: &str =
    "https://github.com/2-Pyramid-Studio/2-Pyramid/releases/download/";

/// 建连最多等 6 秒；20 秒收不到下一块数据视为卡死。后者约束的是相邻数据块
/// 之间的等待，不是整个下载的总时长——大文件慢速但持续在走时不应当被掐断。
const DOWNLOAD_CONNECT_TIMEOUT: Duration = Duration::from_secs(6);
const DOWNLOAD_READ_TIMEOUT: Duration = Duration::from_secs(20);
const SMALL_REQUEST_TIMEOUT: Duration = Duration::from_secs(12);

#[derive(Debug, Clone, PartialEq, Eq)]
struct DownloadCandidate {
    source: DownloadRoute,
    url: String,
}

fn route_for_url(url: &str) -> DownloadRoute {
    match reqwest::Url::parse(url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(str::to_ascii_lowercase))
    {
        Some(host) if host == "dl.2pyr.win" => DownloadRoute::Accelerator,
        _ => DownloadRoute::Github,
    }
}

/// 把 Release API 返回的原始资产地址展开成本次允许尝试的线路。
///
/// 只改写本仓库官方 Release 的资产路径；手工模式不会偷偷越过用户选择。
/// 非官方/旧格式地址仍只允许原地址（并继续受 `is_allowed_download_url` 约束）。
fn download_candidates(
    original_url: &str,
    mode: UpdateDownloadSource,
) -> Result<Vec<DownloadCandidate>, UpdateError> {
    if !is_allowed_download_url(original_url) {
        return Err(UpdateError::new(
            UpdateErrorKind::Blocked,
            format!("下载地址不在白名单: {original_url}"),
        ));
    }
    let rest = original_url
        .strip_prefix(OFFICIAL_RELEASE_PREFIX)
        .or_else(|| original_url.strip_prefix(ACCELERATOR_RELEASE_PREFIX));
    let accelerator = rest.map(|r| format!("{ACCELERATOR_RELEASE_PREFIX}{r}"));
    let github = rest.map(|r| format!("{OFFICIAL_RELEASE_PREFIX}{r}"));
    let original_route = route_for_url(original_url);

    match mode {
        UpdateDownloadSource::Auto => match (accelerator, github) {
            (Some(accelerator), Some(github)) => Ok(vec![
                DownloadCandidate {
                    source: DownloadRoute::Accelerator,
                    url: accelerator,
                },
                DownloadCandidate {
                    source: DownloadRoute::Github,
                    url: github,
                },
            ]),
            _ => Ok(vec![DownloadCandidate {
                source: original_route,
                url: original_url.to_string(),
            }]),
        },
        UpdateDownloadSource::Accelerator => accelerator
            .map(|url| {
                vec![DownloadCandidate {
                    source: DownloadRoute::Accelerator,
                    url,
                }]
            })
            .ok_or_else(|| {
                UpdateError::new(
                    UpdateErrorKind::Blocked,
                    format!(
                        "下载源设为仅加速节点，但该 Release 资产无法映射到 dl.2pyr.win: {original_url}"
                    ),
                )
            }),
        UpdateDownloadSource::Github => {
            if let Some(url) = github {
                Ok(vec![DownloadCandidate {
                    source: DownloadRoute::Github,
                    url,
                }])
            } else if original_route == DownloadRoute::Github {
                Ok(vec![DownloadCandidate {
                    source: DownloadRoute::Github,
                    url: original_url.to_string(),
                }])
            } else {
                Err(UpdateError::new(
                    UpdateErrorKind::Blocked,
                    format!("下载源设为仅 GitHub 直连，但该资产无法映射到官方 Release: {original_url}"),
                ))
            }
        }
    }
}

/// 哪些失败可以由「自动」模式改用备用线路重试。
///
/// 只覆盖线路/传输层与内容完整性问题。本地磁盘、用户取消、白名单拒绝、
/// 资产根本缺失都不是换条线路能解决的，必须原样上抛。SHA 不匹配可以回退，
/// 但重试仍使用同一个 Release 的期望哈希；绝不因换源而放宽校验。
fn can_auto_fallback(kind: UpdateErrorKind) -> bool {
    matches!(
        kind,
        UpdateErrorKind::Network
            | UpdateErrorKind::Timeout
            | UpdateErrorKind::Http
            | UpdateErrorKind::ShaUnreachable
            | UpdateErrorKind::ShaMismatch
            | UpdateErrorKind::Other
    )
}

fn combine_auto_fallback_error(primary: &UpdateError, fallback: UpdateError) -> UpdateError {
    UpdateError::new(
        fallback.kind,
        format!(
            "加速节点失败: {}；回退 GitHub 直连后仍失败: {}",
            primary.detail, fallback.detail
        ),
    )
}

fn configured_download_source() -> UpdateDownloadSource {
    read_config_file()
        .ok()
        .and_then(|cfg| cfg.update_download_source)
        .and_then(|raw| UpdateDownloadSource::parse(&raw))
        .unwrap_or_default()
}

fn small_request_client() -> Result<reqwest::Client, UpdateError> {
    reqwest::Client::builder()
        .connect_timeout(DOWNLOAD_CONNECT_TIMEOUT)
        .timeout(SMALL_REQUEST_TIMEOUT)
        .build()
        .map_err(|e| UpdateError::new(UpdateErrorKind::Other, format!("创建更新请求客户端失败: {e}")))
}

fn installer_request_client() -> Result<reqwest::Client, UpdateError> {
    reqwest::Client::builder()
        .connect_timeout(DOWNLOAD_CONNECT_TIMEOUT)
        .read_timeout(DOWNLOAD_READ_TIMEOUT)
        .build()
        .map_err(|e| UpdateError::new(UpdateErrorKind::Other, format!("创建下载客户端失败: {e}")))
}

fn fetch_should_retry(index: usize, candidate_count: usize, err: &UpdateError) -> bool {
    index == 0 && candidate_count > 1 && can_auto_fallback(err.kind)
}

fn aborted_fetch_error(primary: Option<UpdateError>, current: UpdateError) -> UpdateError {
    match primary {
        Some(primary) => combine_auto_fallback_error(&primary, current),
        None => current,
    }
}

fn parse_update_policy(raw: &[u8]) -> Result<UpdatePolicy, UpdateError> {
    if raw.len() > UPDATE_POLICY_MAX_BYTES {
        return Err(UpdateError::new(
            UpdateErrorKind::Other,
            "update-policy.json 超过 16 KiB 上限",
        ));
    }
    let policy: UpdatePolicy = serde_json::from_slice(raw).map_err(|e| {
        UpdateError::new(
            UpdateErrorKind::Other,
            format!("update-policy.json 解析失败: {e}"),
        )
    })?;
    if policy.schema != UPDATE_POLICY_SCHEMA {
        return Err(UpdateError::new(
            UpdateErrorKind::Other,
            format!("不支持的更新策略 schema: {}", policy.schema),
        ));
    }
    if let Some(below) = policy.applies_below.as_deref() {
        if parse_semver(below).is_none() {
            return Err(UpdateError::new(
                UpdateErrorKind::Other,
                format!("update-policy.json 的 appliesBelow 不是合法版本: {below}"),
            ));
        }
    }
    Ok(policy)
}

/// `appliesBelow` 表示策略只催促低于该版本的客户端。缺省表示适用于所有旧版本。
fn policy_applies_to(policy: &UpdatePolicy, current_version: &str) -> bool {
    match policy.applies_below.as_deref() {
        None => true,
        Some(below) => match (parse_semver(current_version), parse_semver(below)) {
            (Some(current), Some(limit)) => current < limit,
            _ => false,
        },
    }
}

/// 合并旧 tag 优先级与策略优先级：只升不降；策略未生效时保留旧语义。
fn resolve_policy(
    base: UpdatePriority,
    policy: Option<UpdatePolicy>,
    current_version: &str,
) -> (UpdatePriority, Option<UpdatePolicy>) {
    let Some(policy) = policy else {
        return (base, None);
    };
    if policy.schema != UPDATE_POLICY_SCHEMA || !policy_applies_to(&policy, current_version) {
        return (base, None);
    }
    if policy.level.severity() > base.severity() {
        (policy.level.clone(), Some(policy))
    } else if policy.level == base {
        (base, Some(policy))
    } else {
        // 例如 Safe-* tag + optional 策略：本次必须保持强制，策略文案不能把它说轻。
        (base, None)
    }
}

async fn fetch_update_policy_from_url(url: &str) -> Result<UpdatePolicy, UpdateError> {
    if !is_allowed_download_url(&url) {
        return Err(UpdateError::new(
            UpdateErrorKind::Blocked,
            "update-policy.json 不在受信任的下载域",
        ));
    }
    let resp = small_request_client()?
        .get(url)
        .header(USER_AGENT, "2-Pyramid-Updater/2.0")
        .send()
        .await
        .map_err(|e| UpdateError::from_reqwest("fetch update policy", e))?;
    if !resp.status().is_success() {
        return Err(UpdateError::from_status(
            "fetch update policy",
            resp.status(),
            url,
        ));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| UpdateError::from_reqwest("read update policy", e))?;
    if bytes.len() > UPDATE_POLICY_MAX_BYTES {
        return Err(UpdateError::new(
            UpdateErrorKind::Other,
            "update-policy.json 超过 16 KiB 上限",
        ));
    }
    parse_update_policy(&bytes)
}

async fn fetch_update_policy(
    asset: &AssetInfo,
    mode: UpdateDownloadSource,
) -> Result<UpdatePolicy, UpdateError> {
    if asset.size > UPDATE_POLICY_MAX_BYTES as u64 {
        return Err(UpdateError::new(
            UpdateErrorKind::Other,
            "update-policy.json 超过 16 KiB 上限",
        ));
    }
    let candidates = download_candidates(&asset.browser_download_url, mode)?;
    let mut primary_error: Option<UpdateError> = None;
    for (index, candidate) in candidates.iter().enumerate() {
        match fetch_update_policy_from_url(&candidate.url).await {
            Ok(policy) => return Ok(policy),
            Err(err) => {
                if fetch_should_retry(index, candidates.len(), &err) {
                    crate::log_warn!(
                        "update-policy.json 从 {} 获取失败，自动回退 GitHub 直连: {}",
                        candidate.source.label(),
                        err.detail
                    );
                    primary_error = Some(err);
                    continue;
                }
                return Err(aborted_fetch_error(primary_error, err));
            }
        }
    }
    unreachable!("download_candidates 至少返回一条候选线路")
}

/// 读取附加策略；任何失败都静默退回旧解析，不阻断更新。
async fn apply_release_policy(
    release: &mut ReleaseInfo,
    current_version: &str,
    mode: UpdateDownloadSource,
) {
    let Some(asset) = release
        .assets
        .iter()
        .find(|a| a.name == UPDATE_POLICY_ASSET)
        .cloned()
    else {
        return;
    };
    match fetch_update_policy(&asset, mode).await {
        Ok(policy) => {
            let (priority, applied) =
                resolve_policy(release.priority.clone(), Some(policy), current_version);
            release.priority = priority;
            release.policy = applied;
        }
        Err(err) => {
            crate::log_warn!("忽略无效的 update-policy.json，回退旧优先级规则: {}", err.detail);
        }
    }
}

/// 通道过滤同时兼容旧前缀与规范 SemVer prerelease。
/// `master` = 仅稳定；`unstable` = 仅测试；`both` = 两者取最高（旧配置继续有效）。
fn release_in_channel(channel: &str, tag: &str, github_prerelease: bool, version: &str) -> bool {
    let semver_prerelease = parse_semver(version)
        .map(|v| v.is_prerelease())
        .unwrap_or(false);
    let is_test = github_prerelease || is_test_tag(tag) || semver_prerelease;
    match channel {
        "both" => true,
        "unstable" => is_test,
        _ => !is_test,
    }
}

async fn check_github_releases(
    channel: &str,
    current_version: &str,
    download_source: UpdateDownloadSource,
) -> Result<UpdateCheckResult, UpdateError> {
    let releases = fetch_releases().await?;

    let mut parsed: Vec<ReleaseInfo> = releases
        .iter()
        .filter_map(|r| {
            let (version, priority) = parse_tag(&r.tag_name);
            if !release_in_channel(channel, &r.tag_name, r.prerelease, &version) {
                return None;
            }
            Some(ReleaseInfo {
                tag_name: r.tag_name.clone(),
                version,
                name: r.name.clone(),
                body: r.body.clone(),
                published_at: r.published_at.clone(),
                html_url: r.html_url.clone(),
                assets: r.assets.iter().map(|a| AssetInfo {
                    name: a.name.clone(),
                    browser_download_url: a.browser_download_url.clone(),
                    size: a.size,
                    content_type: a.content_type.clone(),
                }).collect(),
                priority,
                is_prerelease: r.prerelease,
                policy: None,
            })
        })
        .collect();

    parsed.sort_by(|a, b| {
        if version_greater(&a.version, &b.version) {
            std::cmp::Ordering::Less
        } else if version_greater(&b.version, &a.version) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });

    let mut latest = parsed.into_iter().next();
    let bump = latest
        .as_ref()
        .map(|r| version_bump(current_version, &r.version))
        .unwrap_or(VersionBump::None);
    // 完整 SemVer 严格升高才算有更新；同核心 prerelease 阶段变化也算。
    let has_update = bump != VersionBump::None;

    // 新协议：默认沿用旧 tag 优先级；若 Release 附有 update-policy.json，仅作升级。
    // major 不再自动升级为 Safe —— 是否强推必须由维护者明确设置。
    if has_update {
        if let Some(ref mut r) = latest {
            apply_release_policy(r, current_version, download_source).await;
        }
    }

    Ok(UpdateCheckResult {
        has_update,
        current_version: current_version.to_string(),
        bump_kind: bump.as_str().to_string(),
        latest: if has_update { latest } else { None },
    })
}

// ── Download (async streaming) ──────────────────────────────

/// 下载域名白名单：安装包与哈希文件只允许从这些主机下载。
/// 响应里返回的 browser_download_url 一律先过这里，防止被篡改的数据
/// 把用户引向任意域名。（镜像源已停用，故白名单同步收掉其域名。）
fn is_allowed_download_url(url: &str) -> bool {
    match reqwest::Url::parse(url) {
        Ok(u) => {
            if u.scheme() != "https" {
                return false;
            }
            u.host_str().map(|h| {
                h == "github.com"
                    || h.ends_with(".github.com")
                    || h == "objects.githubusercontent.com"
                    || h == "dl.2pyr.win"
            }).unwrap_or(false)
        }
        Err(_) => false,
    }
}

/// 且包含所选版本号），防止镜像/响应里塞入别的文件。
fn is_expected_installer_name(name: &str, version: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with("2-pyramid-installer-")
        && lower.contains(&version.to_ascii_lowercase())
}

/// 找安装包。返回 `(资产, 是否命中严格命名)`。
///
/// 严格命名 = `2-Pyramid-Installer-<版本>`；回退分支只为兼容历史上命名不规范的
/// release（那时版本号不一定在文件名里）。回退**不允许**用来走「跳过校验」：
/// 两条弱化叠加（名字不校验 + 字节不校验）就等于完全不设防，所以调用方必须
/// 拿到这个布尔值，在放行跳过之前再判一次。
fn find_windows_asset(release: &ReleaseInfo) -> Result<(&AssetInfo, bool), UpdateError> {
    // 只认符合命名规范的安装包（含版本号）
    let candidates: Vec<&AssetInfo> = release
        .assets
        .iter()
        .filter(|a| {
            (a.name.ends_with(".exe") || a.name.ends_with(".msi"))
                && is_expected_installer_name(&a.name, &release.version)
        })
        .collect();
    for ext in &[".exe", ".msi"] {
        if let Some(asset) = candidates.iter().find(|a| a.name.ends_with(ext)) {
            return Ok((asset, true));
        }
    }
    release
        .assets
        .iter()
        .find(|a| a.name.ends_with(".exe") || a.name.ends_with(".msi"))
        .map(|a| (a, false))
        .ok_or_else(|| {
            UpdateError::new(
                UpdateErrorKind::Asset,
                format!("release {} 没有任何 .exe / .msi 资产", release.tag_name),
            )
        })
}

/// 在 release 资产里找 `<安装包名>.sha256` 校验文件。
fn find_sha256_asset<'a>(
    release: &'a ReleaseInfo,
    installer_name: &str,
) -> Option<&'a AssetInfo> {
    let needle = format!("{}.sha256", installer_name.to_ascii_lowercase());
    release
        .assets
        .iter()
        .find(|a| a.name.to_ascii_lowercase() == needle)
}

/// 下载并解析 .sha256 文件（小文件，上限 4KB）。
async fn fetch_expected_sha256_from_url(url: &str) -> Result<String, UpdateError> {
    if !is_allowed_download_url(&url) {
        // 域名不在白名单 = 有东西试图把校验文件指到别处。这是安全事件，
        // 归 Blocked 而不是「取不到校验文件」—— 后者允许用户跳过。
        return Err(UpdateError::new(
            UpdateErrorKind::Blocked,
            format!("校验文件域名不在白名单: {}", url),
        ));
    }
    let client = small_request_client()?;
    let resp = client
        .get(url)
        .header(USER_AGENT, "2-Pyramid-Updater/2.0")
        .send()
        .await
        .map_err(|e| UpdateError::from_reqwest("fetch sha256", e))?;
    if !resp.status().is_success() {
        return Err(UpdateError::from_status("fetch sha256", resp.status(), url));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| UpdateError::from_reqwest("read sha256", e))?;
    if bytes.len() > 4096 {
        return Err(UpdateError::new(
            UpdateErrorKind::ShaUnreachable,
            "校验文件超过 4KB，不像一份 SHA-256 清单",
        ));
    }
    let text = String::from_utf8_lossy(&bytes);
    let hex = text.split_whitespace().next().unwrap_or_default().trim();
    if hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(hex.to_ascii_lowercase())
    } else {
        Err(UpdateError::new(
            UpdateErrorKind::ShaUnreachable,
            format!("校验文件内容不是 64 位十六进制 SHA-256: {:?}", &text.chars().take(64).collect::<String>()),
        ))
    }
}

/// 获取校验清单。自动模式下优先加速节点，失败后改用 GitHub 直连，但两个
/// 地址都来自同一个 Release 资产；这里只负责取到哈希文本，不改变跳过边界。
async fn fetch_expected_sha256(
    url: &str,
    mode: UpdateDownloadSource,
) -> Result<String, UpdateError> {
    let candidates = download_candidates(url, mode)?;
    let mut primary_error: Option<UpdateError> = None;
    for (index, candidate) in candidates.iter().enumerate() {
        match fetch_expected_sha256_from_url(&candidate.url).await {
            Ok(hex) => return Ok(hex),
            Err(err) => {
                if fetch_should_retry(index, candidates.len(), &err) {
                    crate::log_warn!(
                        "校验文件从 {} 获取失败，自动回退 GitHub 直连: {}",
                        candidate.source.label(),
                        err.detail
                    );
                    primary_error = Some(err);
                    continue;
                }
                return Err(aborted_fetch_error(primary_error, err));
            }
        }
    }
    unreachable!("download_candidates 至少返回一条候选线路")
}

/// 取安装包的期望 SHA-256，并把两种失败按 kind 分开：
///   · `ShaUnreachable` —— 资产在，但取不到 / 读不出 / 解析不了
///
/// 界面上这两句措辞不同（「这个版本没有附校验文件」 vs 「校验文件下载失败」），
/// 但**都能**被用户显式跳过。白名单拒绝（`Blocked`）原样上抛，不参与跳过。
async fn resolve_expected_sha256(
    release: &ReleaseInfo,
    installer_name: &str,
    mode: UpdateDownloadSource,
) -> Result<String, UpdateError> {
    match find_sha256_asset(release, installer_name) {
        Some(sha_asset) => {
            fetch_expected_sha256(&sha_asset.browser_download_url, mode)
                .await
                .map_err(|e| match e.kind {
                    UpdateErrorKind::Blocked => e,
                    _ => UpdateError::new(
                        UpdateErrorKind::ShaUnreachable,
                        format!("{} ; url={}", e.detail, sha_asset.browser_download_url),
                    ),
                })
        }
        None => Err(UpdateError::new(
            UpdateErrorKind::ShaMissing,
            format!(
                "release {} 的资产里没有 {}.sha256",
                release.tag_name, installer_name
            ),
        )),
    }
}

/// 下载安装包到临时目录并（默认）校验 SHA-256。
///
/// `allow_unverified_sha256` 是**用户显式选择**的降级：只有「拿不到校验文件」
/// 那一类失败会被它绕过，哈希不匹配永远拒绝（判据见
/// `UpdateErrorKind::allows_unverified_sha256`）。这个参数不落配置、不记忆 ——
/// 它只对本次下载有效，重试一次就回到强制校验。
///
/// 自动模式按候选线路依次尝试；校验清单只解析一次，备用线路仍核对同一份
/// 期望哈希。每条线路开始前通知界面，避免回退后出现「进度倒回」的错觉。
async fn download_installer(
    app: &AppHandle,
    release: &ReleaseInfo,
    allow_unverified_sha256: bool,
    source_mode: UpdateDownloadSource,
) -> Result<String, UpdateError> {
    let (asset, strict_name) = find_windows_asset(release)?;
    let candidates = download_candidates(&asset.browser_download_url, source_mode)?;

    // SHA-256 默认**强制**：没有校验文件就无法证明安装包完整，一律拒绝更新。
    //    唯一的例外是用户在界面上显式确认了「跳过校验」，且失败类型属于
    //    「拿不到校验文件」；这两种失败本身不是「字节不对」的证据。
    let mut skipped_sha = false;
    let expected_sha256 = match resolve_expected_sha256(release, &asset.name, source_mode).await {
        Ok(hex) => hex,
        Err(err) => {
            if !allow_unverified_sha256 || !err.kind.allows_unverified_sha256() {
                // 注意这里**同时**挡住「哈希不匹配」「白名单拒绝」：
                // 跳过开关只对 ShaMissing / ShaUnreachable 生效。
                crate::log_error!("拒绝更新，校验不可用: {:?} — {}", err.kind, err.detail);
                return Err(err);
            }
            if !strict_name {
                // 文件名回退 + 跳过校验 = 两道边界同时失效，不放行
                crate::log_warn!(
                    "安装包名不符合发布规范，即使跳过校验也不放行: {}",
                    asset.name
                );
                return Err(UpdateError::new(
                    UpdateErrorKind::Blocked,
                    format!(
                        "安装包文件名不符合发布规范（{}），无法在跳过校验的情况下继续",
                        asset.name
                    ),
                ));
            }
            // 留痕：这条日志是事后**唯一**能证明「用户自己选择了降级」的证据，
            // 也是复盘「谁装进来的」时唯一的线索。所以版本、资产名、原因全写。
            crate::log_warn!(
                "用户显式跳过 SHA-256 校验：version={} asset={} reason={:?} detail={}",
                release.version,
                asset.name,
                err.kind,
                err.detail
            );
            skipped_sha = true;
            String::new()
        }
    };

    let mut primary_error: Option<UpdateError> = None;
    for (index, candidate) in candidates.iter().enumerate() {
        if !is_allowed_download_url(&candidate.url) {
            return Err(UpdateError::new(
                UpdateErrorKind::Blocked,
                format!("安装包下载地址不在白名单: {}", candidate.url),
            ));
        }
        let fallback = index > 0;
        let _ = app.emit(
            "update-download-source",
            DownloadSourceEvent {
                source: candidate.source,
                fallback,
            },
        );
        // 回退时从 0 重新下载；先清掉上一轮显示在界面上的进度。
        let _ = app.emit(
            "update-download-progress",
            DownloadProgress {
                downloaded: 0,
                total: asset.size,
            },
        );
        crate::log_info!(
            "update download attempt: tag={} source={} fallback={} url={}",
            release.tag_name,
            candidate.source.label(),
            fallback,
            candidate.url
        );
        match download_installer_from_url(
            app,
            asset,
            &candidate.url,
            &expected_sha256,
            skipped_sha,
        )
        .await
        {
            Ok(path) => return Ok(path),
            Err(err) => {
                // 用户已经点了取消：即使此刻恰好收到超时/断流，也不能把
                // 它当成自动回退的理由再开一轮。取消优先于备用线路。
                if CANCEL_REQUESTED.load(Ordering::SeqCst) {
                    return Err(UpdateError::new(
                        UpdateErrorKind::Cancelled,
                        format!("用户已取消，不切换到备用线路: {}", err.detail),
                    ));
                }
                if fetch_should_retry(index, candidates.len(), &err) {
                    crate::log_warn!(
                        "安装包从 {} 下载失败，自动回退 GitHub 直连（从头下载并重新校验）: {}",
                        candidate.source.label(),
                        err.detail
                    );
                    primary_error = Some(err);
                    continue;
                }
                return Err(aborted_fetch_error(primary_error, err));
            }
        }
    }
    unreachable!("download_candidates 至少返回一条候选线路")
}

async fn download_installer_from_url(
    app: &AppHandle,
    asset: &AssetInfo,
    url: &str,
    expected_sha256: &str,
    skipped_sha: bool,
) -> Result<String, UpdateError> {
    let download_url = url;
    let temp_dir = std::env::temp_dir().join("2_pyramid_update");
    fs::create_dir_all(&temp_dir).map_err(|e| {
        UpdateError::new(
            UpdateErrorKind::Disk,
            format!("创建临时目录失败: {} ({})", temp_dir.display(), e),
        )
    })?;

    let file_path = temp_dir.join(&asset.name);
    let file_path_str = file_path.to_string_lossy().to_string();

    // 3. 先清掉上一次的半成品。
    //
    // `File::create` 会截断同名文件，但**只在能打开的前提下**：上次留下的
    // 半成品可能正被占用（杀毒在扫、上一轮取消后句柄还没释放），于是「重试」
    // 看起来什么都没发生，或者留下一个大小不对的文件被安装器拒绝。
    // 这里先删再建，删不掉就直接报磁盘错误 —— 把问题说清楚，而不是留个坏文件。
    //
    // 只删**本次的目标路径**，不清空整个 temp 目录：用户可能刚下完一份正在
    // 等手动安装，扫全目录迟早会把它删掉。
    if file_path.exists() {
        fs::remove_file(&file_path).map_err(|e| {
            UpdateError::new(
                UpdateErrorKind::Disk,
                format!("清理上次的临时文件失败: {} ({})", file_path_str, e),
            )
        })?;
        crate::log_info!("cleared previous partial installer: {}", file_path_str);
    }

    crate::log_info!("downloading {} ({} bytes)", download_url, asset.size);

    // 请求还没发出去就已被取消：别把几十 MB 白下一遍
    if CANCEL_REQUESTED.load(Ordering::SeqCst) {
        return Err(UpdateError::new(
            UpdateErrorKind::Cancelled,
            "下载在发出请求前被取消",
        ));
    }

    let client = installer_request_client()?;
    let mut resp = client
        .get(download_url)
        .header(USER_AGENT, "2-Pyramid-Updater/2.0")
        .send()
        .await
        .map_err(|e| UpdateError::from_reqwest("download installer", e))?;

    // 原来这里**不查状态码**：404 的 HTML 页面会被当成安装包写进 .exe，
    // 再由哈希校验兜住。兜得住，但用户看到的是「校验失败」，方向被带偏。
    // 现在提前判状态码并归到 Http。
    if !resp.status().is_success() {
        return Err(UpdateError::from_status(
            "download installer",
            resp.status(),
            download_url,
        ));
    }

    let total = resp.content_length().unwrap_or(asset.size);
    let mut downloaded: u64 = 0;
    let mut last_emit: u64 = 0;
    let mut file = fs::File::create(&file_path).map_err(|e| {
        UpdateError::new(
            UpdateErrorKind::Disk,
            format!("创建文件失败: {} ({})", file_path_str, e),
        )
    })?;
    // sha2 的 new()/update()/finalize() 都来自 Digest trait，需先引入
    use sha2::Digest;
    let mut hasher = sha2::Sha256::new();
    let mut cancelled = false;

    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| UpdateError::from_reqwest("read installer body", e))?
    {
        // 取消只在数据块之间判：写到一半的半块扔不掉，那是「文件损坏」而不是
        // 「取消」。中断延迟 = 一个 chunk 的到达时间，通常 < 1s。
        if CANCEL_REQUESTED.load(Ordering::SeqCst) {
            cancelled = true;
            break;
        }
        file.write_all(&chunk).map_err(|e| {
            // 这里**不**顺手删文件：句柄还开着，Windows 上删不掉。
            // 第 3 步的清理会在下一次下载前把它收掉。
            UpdateError::new(
                UpdateErrorKind::Disk,
                format!("写文件失败: {} ({})", file_path_str, e),
            )
        })?;
        // 边下载边算哈希
        hasher.update(&chunk);
        downloaded += chunk.len() as u64;

        // Emit progress every ~512KB — avoids flooding the JS event loop
        if downloaded.saturating_sub(last_emit) >= 512 * 1024 || downloaded >= total {
            let _ = app.emit(
                "update-download-progress",
                DownloadProgress { downloaded, total },
            );
            last_emit = downloaded;
        }
    }

    file.flush().map_err(|e| {
        UpdateError::new(
            UpdateErrorKind::Disk,
            format!("刷新文件失败: {} ({})", file_path_str, e),
        )
    })?;
    // 显式关句柄再删：Windows 上「打开中的文件」remove_file 会失败，
    // 否则取消后会留下一个半成品文件，和「已取消」的界面状态不一致。
    drop(file);

    if cancelled {
        let _ = fs::remove_file(&file_path);
        crate::log_warn!(
            "下载已取消（已下载 {} / {} 字节），临时文件已删除: {}",
            downloaded,
            total,
            file_path_str
        );
        return Err(UpdateError::new(
            UpdateErrorKind::Cancelled,
            format!("用户取消，已丢弃 {} 字节", downloaded),
        ));
    }

    // 长度对不上当传输中断处理。**跳过校验的分支尤其需要这一条**：
    // 那里没有哈希兜底，尺寸是唯一还能拦住「下了一半却被当成装好」的东西。
    if total > 0 && downloaded != total {
        let _ = fs::remove_file(&file_path);
        return Err(UpdateError::new(
            UpdateErrorKind::Network,
            format!("下载不完整：期望 {} 字节，实际 {}", total, downloaded),
        ));
    }

    // 4. 校验。跳过时仍然把实际哈希算完并写进日志 —— 那是事后唯一能比对的凭据。
    {
        let actual = format!("{:x}", hasher.finalize());
        if skipped_sha {
            crate::log_warn!(
                "未校验的安装包已落盘（用户显式跳过校验）: {} sha256={}",
                file_path_str,
                actual
            );
        } else if !actual.eq_ignore_ascii_case(&expected_sha256) {
            let _ = fs::remove_file(&file_path);
            crate::log_error!(
                "sha256 mismatch: expected={} actual={} file={}",
                expected_sha256,
                actual,
                file_path_str
            );
            return Err(UpdateError::new(
                UpdateErrorKind::ShaMismatch,
                format!("期望 {}，实际 {}（文件已删除）", expected_sha256, actual),
            ));
        } else {
            crate::log_info!("sha256 verified: {}", expected_sha256);
        }
    }

    // Final progress event
    let _ = app.emit(
        "update-download-progress",
        DownloadProgress { downloaded: total, total },
    );

    crate::log_info!("downloaded installer to {}", file_path_str);
    Ok(file_path_str)
}

// ── Install ──────────────────────────────────────────────────

fn update_marker_path() -> Result<std::path::PathBuf, String> {
    let base = dirs::config_dir()
        .ok_or_else(|| "Failed to get config directory".to_string())?;
    Ok(base
        .join("2-Pyramid")
        .join("KyanitePackTool")
        .join(".update_done"))
}

fn write_update_marker(new_version: &str) -> Result<(), String> {
    let path = update_marker_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create directory: {}", e))?;
    }
    fs::write(&path, new_version)
        .map_err(|e| format!("Failed to write update marker: {}", e))?;
    Ok(())
}

fn launch_installer(path: &str) -> Result<(), String> {
    // Microsoft Store（feature = "store"）禁止拉起外部安装器 / msiexec，
    // 以通过 WACK「已阻止的可执行文件」。商店渠道请走 Store 更新。
    #[cfg(feature = "store")]
    {
        let _ = path;
        Err(
            "Microsoft Store 版请通过商店更新，不支持拉起本地安装器。\
             Store builds update via the Microsoft Store only."
                .to_string(),
        )
    }

    #[cfg(not(feature = "store"))]
    {
        crate::log_info!("launching installer: {}", path);

        if path.ends_with(".msi") {
            Command::new("msiexec")
                .args(["/i", path])
                .spawn()
                .map_err(|e| format!("Failed to launch MSI installer: {}", e))?;
            return Ok(());
        }

        // 自制安装器：更新时打开图形向导（覆盖更新页），由用户确认后覆盖安装。
        // 传 --from-app：检测到已安装时进入更新模式，而不是全新安装流程。
        // 不要用 --silent：更新场景需要可见反馈，且旧 exe 退出时机由向导控制，
        // 避免静默解压撞上文件锁。
        Command::new(path)
            .arg("--from-app")
            .spawn()
            .map_err(|e| format!("Failed to launch installer: {}", e))?;

        Ok(())
    }
}

// ── Current version ──────────────────────────────────────────

fn current_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

// ── Tauri commands ───────────────────────────────────────────

#[tauri::command]
pub async fn check_for_update(app: AppHandle, channel: Option<String>) -> Result<UpdateCheckResult, UpdateError> {
    let cfg = read_config_file().unwrap_or_default();
    let channel = channel.unwrap_or_else(|| {
        cfg.update_channel.clone().unwrap_or_else(|| "master".to_string())
    });
    let download_source = cfg
        .update_download_source
        .as_deref()
        .and_then(UpdateDownloadSource::parse)
        .unwrap_or_default();
    crate::log_info!(
        "checking for update, channel={} download_source={}",
        channel,
        download_source.as_str()
    );
    check_github_releases(&channel, &current_version(), download_source).await
}

/// 下载更新。
///
/// `allowUnverifiedSha256`（前端 camelCase）是用户显式确认过的降级开关，
/// 缺省 `false` —— 旧前端不传这个参数时行为与改造前完全一致（强制校验）。
#[tauri::command]
pub async fn download_update(
    app: AppHandle,
    tag_name: String,
    allow_unverified_sha256: Option<bool>,
) -> Result<String, UpdateError> {
    let allow_unverified = allow_unverified_sha256.unwrap_or(false);
    let source_mode = configured_download_source();
    crate::log_info!(
        "download_update requested for tag={} (skip_sha={}, download_source={})",
        tag_name,
        allow_unverified,
        source_mode.as_str()
    );

    // 互斥在**第一个 await 之前**拿到：否则两路请求会一起走到 fetch_releases，
    // 等它们都拿到守卫时早已各自浪费一次网络往返。
    let _guard = DownloadGuard::acquire()?;

    let releases = fetch_releases().await?;

    let (version_str, _priority) = parse_tag(&tag_name);
    let release = releases
        .iter()
        .find(|r| {
            let (v, _) = parse_tag(&r.tag_name);
            v == version_str
        })
        .ok_or_else(|| {
            UpdateError::new(
                UpdateErrorKind::Asset,
                format!("找不到 tag {} 对应的 release（可能已被撤回）", tag_name),
            )
        })?;

    let ri = ReleaseInfo {
        tag_name: release.tag_name.clone(),
        version: version_str,
        name: release.name.clone(),
        body: release.body.clone(),
        published_at: release.published_at.clone(),
        html_url: release.html_url.clone(),
        assets: release
            .assets
            .iter()
            .map(|a| AssetInfo {
                name: a.name.clone(),
                browser_download_url: a.browser_download_url.clone(),
                size: a.size,
                content_type: a.content_type.clone(),
            })
            .collect(),
        priority: _priority,
        is_prerelease: release.prerelease,
        policy: None,
    };

    download_installer(&app, &ri, allow_unverified, source_mode).await
}

/// 取消正在进行的下载。
///
/// 没有下载在跑时返回 `false` 而不是报错 —— 界面上的取消按钮完全可能在下载
/// 刚好结束的那一帧被点到，那不该变成一个红色错误。
#[tauri::command]
pub fn cancel_update_download() -> bool {
    if !DOWNLOADING.load(Ordering::SeqCst) {
        return false;
    }
    CANCEL_REQUESTED.store(true, Ordering::SeqCst);
    crate::log_warn!("收到取消下载请求，将在下一个数据块处中止");
    true
}

#[tauri::command]
pub fn install_update(app: AppHandle, installer_path: String, new_version: String) -> Result<(), UpdateError> {
    if let Err(e) = write_update_marker(&new_version) {
        // 标记写不进去不该拦住安装，但必须留痕：读不到标记，下次启动就不会
        // 提示「已成功更新到 vX」，用户会以为没更新成。
        crate::log_warn!("更新标记写入失败（不阻断安装）: {}", e);
    }
    launch_installer(&installer_path)
        .map_err(|e| UpdateError::new(UpdateErrorKind::Install, e))?;
    // 给安装向导一点启动时间再退出旧程序（子进程独立运行，不随父进程消失）
    std::thread::sleep(std::time::Duration::from_millis(1500));
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub fn get_update_channel() -> Result<String, String> {
    let cfg = read_config_file()?;
    Ok(cfg.update_channel.unwrap_or_else(|| "master".to_string()))
}

#[tauri::command]
pub fn set_update_channel(channel: String) -> Result<(), String> {
    // master = 仅稳定；unstable = 仅测试；both = 同时接受两个通道
    if channel != "master" && channel != "unstable" && channel != "both" {
        return Err(format!("Invalid update channel: {}", channel));
    }
    let mut cfg = read_config_file()?;
    cfg.update_channel = Some(channel);
    write_config_file(&cfg)?;
    Ok(())
}

#[tauri::command]
pub fn get_update_download_source() -> Result<String, String> {
    let cfg = read_config_file()?;
    let mode = cfg
        .update_download_source
        .as_deref()
        .and_then(UpdateDownloadSource::parse)
        .unwrap_or_default();
    Ok(mode.as_str().to_string())
}

#[tauri::command]
pub fn set_update_download_source(source: String) -> Result<(), String> {
    let mode = UpdateDownloadSource::parse(&source)
        .ok_or_else(|| format!("Invalid update download source: {source}"))?;
    let mut cfg = read_config_file()?;
    cfg.update_download_source = Some(mode.as_str().to_string());
    write_config_file(&cfg)?;
    Ok(())
}

#[tauri::command]
pub fn check_update_marker() -> Result<Option<String>, String> {
    let path = update_marker_path()?;
    if !path.exists() {
        return Ok(None);
    }
    let version = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read update marker: {}", e))?;
    let _ = fs::remove_file(&path);
    Ok(Some(version.trim().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 造一个只带资产的 release，供查找类测试用。
    fn fixture(version: &str, assets: &[(&str, &str)]) -> ReleaseInfo {
        ReleaseInfo {
            tag_name: format!("Stable-{}", version),
            version: version.to_string(),
            name: format!("2-Pyramid {}", version),
            body: String::new(),
            published_at: "2026-01-01T00:00:00Z".to_string(),
            html_url: "https://github.com/2-Pyramid-Studio/2-Pyramid/releases".to_string(),
            assets: assets
                .iter()
                .map(|(name, url)| AssetInfo {
                    name: (*name).to_string(),
                    browser_download_url: (*url).to_string(),
                    size: 1024,
                    content_type: "application/octet-stream".to_string(),
                })
                .collect(),
            priority: UpdatePriority::Optional,
            is_prerelease: false,
            policy: None,
        }
    }

    // ── 安全边界：跳过校验只对「拿不到校验文件」生效 ──────────
    //
    // 这条测试是「不许降低安全边界」的可执行版本。以后有人想给 Mismatch
    // 也开一个跳过出口，会先在这里撞红。
    #[test]
    fn sha_skip_only_for_missing_or_unreachable() {
        assert!(UpdateErrorKind::ShaMissing.allows_unverified_sha256());
        assert!(UpdateErrorKind::ShaUnreachable.allows_unverified_sha256());

        assert!(!UpdateErrorKind::ShaMismatch.allows_unverified_sha256());
        assert!(!UpdateErrorKind::Blocked.allows_unverified_sha256());
        assert!(!UpdateErrorKind::Cancelled.allows_unverified_sha256());
        assert!(!UpdateErrorKind::Network.allows_unverified_sha256());
        assert!(!UpdateErrorKind::Disk.allows_unverified_sha256());
        assert!(!UpdateErrorKind::Other.allows_unverified_sha256());
    }

    // 前端按 kind 选文案，键名必须与 TS 侧的 UpdateErrorKind 字面量一致。
    // 序列化格式一旦漂移（比如变成 "ShaMissing"），界面会退回通用措辞，
    // 而这种失效在编译期看不出来 —— 只能靠这条测试钉住。
    #[test]
    fn error_serializes_with_camel_case_kind() {
        let json = serde_json::to_string(&UpdateError::new(UpdateErrorKind::ShaMismatch, "d"))
            .expect("serialize");
        assert!(json.contains("\"kind\":\"shaMismatch\""), "{json}");
        assert!(json.contains("\"detail\":\"d\""), "{json}");

        let json = serde_json::to_string(&UpdateError::new(UpdateErrorKind::ShaUnreachable, ""))
            .expect("serialize");
        assert!(json.contains("\"kind\":\"shaUnreachable\""), "{json}");
    }

    #[test]
    fn download_url_whitelist() {
        assert!(is_allowed_download_url(
            "https://github.com/2-Pyramid-Studio/2-Pyramid/releases/download/x/a.exe"
        ));
        assert!(is_allowed_download_url(
            "https://objects.githubusercontent.com/github-production-release-asset/x"
        ));
        assert!(is_allowed_download_url(
            "https://dl.2pyr.win/releases/download/Stable-2.209.1/2-Pyramid-Installer-2.209.1.exe"
        ));
        // 子域放行（GitHub 的下载会跳到 objects.githubusercontent.com 这类子域）
        assert!(is_allowed_download_url("https://api.github.com/x"));
        // 其它域名一律拒 —— 包括形似域名（evil-github.com 不是 .github.com）
        assert!(!is_allowed_download_url("https://evil.com/a.exe"));
        assert!(!is_allowed_download_url("https://evil-github.com/a.exe"));
        assert!(!is_allowed_download_url("https://github.com.evil.net/a.exe"));
        assert!(!is_allowed_download_url("https://dl.2pyr.win.evil.com/a.exe"));
        assert!(!is_allowed_download_url("http://dl.2pyr.win/a.exe"));
        assert!(!is_allowed_download_url("file:///C:/a.exe"));
        assert!(!is_allowed_download_url("not a url"));
    }

    #[test]
    fn download_candidates_follow_mode_and_fallback_order() {
        let github = "https://github.com/2-Pyramid-Studio/2-Pyramid/releases/download/2.210.0/2-Pyramid-Installer-2.210.0.exe";
        let accelerator = "https://dl.2pyr.win/releases/download/2.210.0/2-Pyramid-Installer-2.210.0.exe";

        let auto = download_candidates(github, UpdateDownloadSource::Auto).expect("auto");
        assert_eq!(
            auto,
            vec![
                DownloadCandidate {
                    source: DownloadRoute::Accelerator,
                    url: accelerator.to_string(),
                },
                DownloadCandidate {
                    source: DownloadRoute::Github,
                    url: github.to_string(),
                },
            ]
        );

        let only_accelerator =
            download_candidates(github, UpdateDownloadSource::Accelerator).expect("accelerator");
        assert_eq!(
            only_accelerator,
            vec![DownloadCandidate {
                source: DownloadRoute::Accelerator,
                url: accelerator.to_string(),
            }]
        );

        let only_github =
            download_candidates(github, UpdateDownloadSource::Github).expect("github");
        assert_eq!(
            only_github,
            vec![DownloadCandidate {
                source: DownloadRoute::Github,
                url: github.to_string(),
            }]
        );
        // 即使 API 返回的已经是加速地址，显式「仅 GitHub」也能还原官方直连。
        assert_eq!(
            download_candidates(accelerator, UpdateDownloadSource::Github).expect("reverse"),
            vec![DownloadCandidate {
                source: DownloadRoute::Github,
                url: github.to_string(),
            }]
        );
        // 自动模式面对已经是加速域的地址时不会生成重复候选。
        let normalized =
            download_candidates(accelerator, UpdateDownloadSource::Auto).expect("normalize");
        assert_eq!(normalized.len(), 2);
        assert_eq!(normalized[0].source, DownloadRoute::Accelerator);
        assert_eq!(normalized[1].source, DownloadRoute::Github);

        // 非本仓库官方 Release 路径不能伪造映射；自动模式保留原址且仅尝试一次。
        let other = "https://github.com/other/repo/releases/download/v1/a.exe";
        assert_eq!(
            download_candidates(other, UpdateDownloadSource::Auto).expect("legacy auto"),
            vec![DownloadCandidate {
                source: DownloadRoute::Github,
                url: other.to_string(),
            }]
        );
        assert!(matches!(
            download_candidates(other, UpdateDownloadSource::Accelerator),
            Err(UpdateError {
                kind: UpdateErrorKind::Blocked,
                ..
            })
        ));
        assert_eq!(
            download_candidates(other, UpdateDownloadSource::Github).expect("legacy github"),
            vec![DownloadCandidate {
                source: DownloadRoute::Github,
                url: other.to_string(),
            }]
        );
        assert!(matches!(
            download_candidates("https://evil.example/a.exe", UpdateDownloadSource::Auto),
            Err(UpdateError {
                kind: UpdateErrorKind::Blocked,
                ..
            })
        ));
    }

    #[test]
    fn download_source_mode_is_strict_and_defaults_to_auto() {
        assert_eq!(UpdateDownloadSource::default(), UpdateDownloadSource::Auto);
        assert_eq!(
            UpdateDownloadSource::parse(" Auto "),
            Some(UpdateDownloadSource::Auto)
        );
        assert_eq!(
            UpdateDownloadSource::parse("accelerator"),
            Some(UpdateDownloadSource::Accelerator)
        );
        assert_eq!(
            UpdateDownloadSource::parse("github"),
            Some(UpdateDownloadSource::Github)
        );
        assert_eq!(UpdateDownloadSource::parse("mirror"), None);
        for mode in [
            UpdateDownloadSource::Auto,
            UpdateDownloadSource::Accelerator,
            UpdateDownloadSource::Github,
        ] {
            assert_eq!(UpdateDownloadSource::parse(mode.as_str()), Some(mode));
        }
    }

    #[test]
    fn auto_fallback_only_for_transport_or_integrity_failures() {
        for kind in [
            UpdateErrorKind::Network,
            UpdateErrorKind::Timeout,
            UpdateErrorKind::Http,
            UpdateErrorKind::ShaUnreachable,
            UpdateErrorKind::ShaMismatch,
            UpdateErrorKind::Other,
        ] {
            assert!(can_auto_fallback(kind), "{kind:?} should allow fallback");
        }
        for kind in [
            UpdateErrorKind::Disk,
            UpdateErrorKind::ShaMissing,
            UpdateErrorKind::Asset,
            UpdateErrorKind::Blocked,
            UpdateErrorKind::Busy,
            UpdateErrorKind::Cancelled,
            UpdateErrorKind::Install,
        ] {
            assert!(!can_auto_fallback(kind), "{kind:?} must not fallback");
        }

        let network = UpdateError::new(UpdateErrorKind::Network, "offline");
        assert!(fetch_should_retry(0, 2, &network));
        assert!(!fetch_should_retry(1, 2, &network));
        assert!(!fetch_should_retry(0, 1, &network));
        let blocked = UpdateError::new(UpdateErrorKind::Blocked, "bad host");
        assert!(!fetch_should_retry(0, 2, &blocked));
    }

    #[test]
    fn combined_fallback_error_keeps_both_legs_and_final_kind() {
        let primary = UpdateError::new(UpdateErrorKind::Timeout, "dl timed out");
        let fallback = UpdateError::new(UpdateErrorKind::Http, "github 503");
        let combined = combine_auto_fallback_error(&primary, fallback);
        assert!(matches!(combined.kind, UpdateErrorKind::Http));
        assert!(combined.detail.contains("dl timed out"), "{}", combined.detail);
        assert!(combined.detail.contains("github 503"), "{}", combined.detail);
    }

    #[test]
    fn download_source_event_matches_frontend_contract() {
        let event = DownloadSourceEvent {
            source: DownloadRoute::Github,
            fallback: true,
        };
        let value = serde_json::to_value(event).expect("serialize event");
        assert_eq!(value["source"], "github");
        assert_eq!(value["fallback"], true);

        let event = DownloadSourceEvent {
            source: DownloadRoute::Accelerator,
            fallback: false,
        };
        let value = serde_json::to_value(event).expect("serialize event");
        assert_eq!(value["source"], "accelerator");
        assert_eq!(value["fallback"], false);
    }

    #[test]
    fn installer_name_must_carry_release_version() {
        assert!(is_expected_installer_name(
            "2-Pyramid-Installer-2.203.0.exe",
            "2.203.0"
        ));
        // 大写也认（比较前统一 lowercase）
        assert!(is_expected_installer_name(
            "2-PYRAMID-INSTALLER-2.203.0.EXE",
            "2.203.0"
        ));
        assert!(!is_expected_installer_name(
            "2-Pyramid-Installer-2.202.0.exe",
            "2.203.0"
        ));
        assert!(!is_expected_installer_name("setup.exe", "2.203.0"));
    }

    // 严格命名命中 → strict = true；只有历史命名的回退 → strict = false。
    // 跳过校验时调用方必须看到 false 并拒绝，所以这个布尔值不能省。
    #[test]
    fn find_windows_asset_reports_whether_name_is_strict() {
        let strict = fixture(
            "2.203.0",
            &[
                ("2-Pyramid-Installer-2.203.0.exe", "https://github.com/x/a.exe"),
                ("2-Pyramid-Installer-2.203.0.exe.sha256", "https://github.com/x/a.sha256"),
            ],
        );
        let (asset, is_strict) = find_windows_asset(&strict).expect("strict asset");
        assert_eq!(asset.name, "2-Pyramid-Installer-2.203.0.exe");
        assert!(is_strict);

        // 版本号不在文件名里：回退分支能找到，但必须标成「非严格」
        let legacy = fixture("2.203.0", &[("2-Pyramid-Setup.exe", "https://github.com/x/s.exe")]);
        let (asset, is_strict) = find_windows_asset(&legacy).expect("fallback asset");
        assert_eq!(asset.name, "2-Pyramid-Setup.exe");
        assert!(!is_strict, "回退命中的必须是 strict=false，否则跳过校验会绕过命名边界");

        let empty = fixture("2.203.0", &[]);
        let err = find_windows_asset(&empty).expect_err("no asset");
        assert_eq!(err.kind, UpdateErrorKind::Asset);
    }

    #[test]
    fn find_windows_asset_prefers_exe() {
        let r = fixture(
            "2.203.0",
            &[
                ("2-Pyramid-Installer-2.203.0.msi", "https://github.com/x/a.msi"),
                ("2-Pyramid-Installer-2.203.0.exe", "https://github.com/x/a.exe"),
            ],
        );
        let (asset, _) = find_windows_asset(&r).expect("asset");
        assert_eq!(asset.name, "2-Pyramid-Installer-2.203.0.exe");
    }

    #[test]
    fn finds_matching_sha256_asset() {
        let r = fixture(
            "2.203.0",
            &[
                ("2-Pyramid-Installer-2.203.0.exe", "https://github.com/x/a.exe"),
                ("2-Pyramid-Installer-2.203.0.exe.sha256", "https://github.com/x/a.sha256"),
            ],
        );
        let sha = find_sha256_asset(&r, "2-Pyramid-Installer-2.203.0.exe").expect("sha asset");
        assert_eq!(sha.name, "2-Pyramid-Installer-2.203.0.exe.sha256");

        // 名字不匹配（多一个 .exe）时不能乱配一个哈希文件回去
        assert!(find_sha256_asset(&r, "2-Pyramid-Installer-2.203.0.msi").is_none());
    }

    #[test]
    fn parse_semver_keeps_legacy_leniency_and_full_prerelease() {
        assert_eq!(parse_semver("2.2.0"), parse_semver("2.2"));
        assert_eq!(parse_semver("v2.2.0"), parse_semver("2.2.0"));
        let v = parse_semver("v2.1.5").expect("legacy v prefix");
        assert_eq!((v.major, v.minor, v.patch), (2, 1, 5));
        assert!(!v.is_prerelease());

        let beta = parse_semver("2.2.0-beta.1").expect("prerelease");
        assert_eq!((beta.major, beta.minor, beta.patch), (2, 2, 0));
        assert!(beta.is_prerelease());
        assert_eq!(beta.pre.len(), 2);

        // build metadata 合法但按 SemVer 不参与优先级/相等比较。
        assert_eq!(parse_semver("2.2.0+build.7"), parse_semver("2.2.0"));
        assert_eq!(
            parse_semver("2.2.0-beta.1+exp.sha.5114f85"),
            parse_semver("2.2.0-beta.1")
        );

        for bad in [
            "",
            "not-a-version",
            "2.2.0-",
            "2.2.0+",
            "2.2.0-beta..1",
            "2.2.0-beta.1+",
            "2.2.0.1",
            "2.2.x",
        ] {
            assert!(parse_semver(bad).is_none(), "应拒绝非法版本: {bad}");
        }
    }

    #[test]
    fn version_greater_follows_semver_precedence() {
        assert!(version_greater("2.2.0", "2.1.9"));
        assert!(version_greater("3.0.0", "2.99.99"));
        assert!(version_greater("2.1.1", "2.1.0"));
        assert!(!version_greater("2.1.0", "2.1.0"));
        assert!(!version_greater("2.0.9", "2.1.0"));

        // SemVer 2.0.0 官方优先级链（build metadata 不参与）。
        let chain = [
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
        ];
        for pair in chain.windows(2) {
            assert!(version_greater(pair[1], pair[0]), "{} > {}", pair[1], pair[0]);
            assert!(!version_greater(pair[0], pair[1]), "{} 不应 > {}", pair[0], pair[1]);
        }

        assert!(version_greater("2.210.0-beta.2", "2.210.0-beta.1"));
        assert!(version_greater("2.210.0-beta.10", "2.210.0-beta.2"));
        assert!(version_greater("2.210.0", "2.210.0-beta.2"));
        assert!(!version_greater("2.210.0-beta.2", "2.210.0"));
        assert!(version_greater("2.210.0-beta.1", "2.209.1"));
        assert!(!version_greater("2.210.0-beta.1+build.1", "2.210.0-beta.1+build.2"));
    }

    #[test]
    fn version_bump_handles_prerelease_graduation() {
        assert_eq!(version_bump("2.1.5", "2.2.0"), VersionBump::Minor);
        assert_eq!(version_bump("2.2.0", "3.0.0"), VersionBump::Major);
        assert_eq!(version_bump("2.2.0", "2.2.1"), VersionBump::Patch);
        assert_eq!(version_bump("2.2.0", "2.2.0"), VersionBump::None);
        assert_eq!(version_bump("2.3.0", "2.2.0"), VersionBump::None);
        assert_eq!(version_bump("3.0.0", "2.9.9"), VersionBump::None);
        assert_eq!(
            version_bump("2.210.0-beta.1", "2.210.0-beta.2"),
            VersionBump::Prerelease
        );
        assert_eq!(
            version_bump("2.210.0-beta.2", "2.210.0"),
            VersionBump::Prerelease
        );
        assert_eq!(version_bump("2.210.0", "2.210.0-rc.1"), VersionBump::None);
    }

    #[test]
    fn priority_serialization_preserves_old_values_and_adds_important() {
        assert_eq!(
            serde_json::to_string(&UpdatePriority::Optional).unwrap(),
            "\"optional\""
        );
        assert_eq!(
            serde_json::to_string(&UpdatePriority::Safe).unwrap(),
            "\"safe\""
        );
        assert_eq!(
            serde_json::to_string(&UpdatePriority::Important).unwrap(),
            "\"important\""
        );
    }

    #[test]
    fn policy_parses_important_and_applies_below() {
        let raw = r#"{
            "schema": 1,
            "level": "important",
            "appliesBelow": "2.210.0",
            "title": {"zh-CN": "重要更新", "en-US": "Important update"},
            "message": {"zh-CN": "请升级", "en-US": "Please upgrade"}
        }"#
        .as_bytes();
        let p = parse_update_policy(raw).expect("policy");
        assert_eq!(p.level, UpdatePriority::Important);
        assert_eq!(p.title.get("zh-CN").unwrap(), "重要更新");
        assert!(policy_applies_to(&p, "2.209.1"));
        assert!(!policy_applies_to(&p, "2.210.0"));
        assert!(!policy_applies_to(&p, "2.210.1"));

        // 缺省 appliesBelow 适用于全部旧版本；schema / level / 上限非法则整份忽略。
        let all = br#"{"schema":1,"level":"important"}"#;
        assert!(policy_applies_to(&parse_update_policy(all).unwrap(), "9.9.9"));
        assert!(parse_update_policy(br#"{"schema":2,"level":"important"}"#).is_err());
        assert!(parse_update_policy(br#"{"schema":1,"level":"unknown"}"#).is_err());
        assert!(parse_update_policy(br#"{"schema":1,"level":"important","appliesBelow":"nope"}"#).is_err());
        assert!(parse_update_policy(&vec![b' '; UPDATE_POLICY_MAX_BYTES + 1]).is_err());
    }

    #[test]
    fn policy_only_escalates_and_preserves_safe_tag() {
        let important = || {
            parse_update_policy(br#"{"schema":1,"level":"important","appliesBelow":"2.210.0"}"#)
                .unwrap()
        };
        let (prio, applied) =
            resolve_policy(UpdatePriority::Optional, Some(important()), "2.209.1");
        assert_eq!(prio, UpdatePriority::Important);
        assert_eq!(applied.unwrap().level, UpdatePriority::Important);

        // 超出 appliesBelow：策略不生效，保留旧解析结果。
        let (prio, applied) =
            resolve_policy(UpdatePriority::Optional, Some(important()), "2.210.0");
        assert_eq!(prio, UpdatePriority::Optional);
        assert!(applied.is_none());

        // Safe-* 永不被较弱策略降级，也不会挂上「可选」文案。
        let optional = parse_update_policy(br#"{"schema":1,"level":"optional"}"#).unwrap();
        let (prio, applied) = resolve_policy(UpdatePriority::Safe, Some(optional.clone()), "2.209.1");
        assert_eq!(prio, UpdatePriority::Safe);
        assert!(applied.is_none());
        let (prio, applied) = resolve_policy(UpdatePriority::Safe, Some(important()), "2.209.1");
        assert_eq!(prio, UpdatePriority::Safe);
        assert!(applied.is_none());

        // 无策略时完全沿用旧规则：缺省 optional，major 不再悄悄升级成 Safe。
        let (prio, applied) = resolve_policy(UpdatePriority::Optional, None, "2.209.0");
        assert_eq!(prio, UpdatePriority::Optional);
        assert!(applied.is_none());
    }

    #[test]
    fn legacy_tags_stay_readable_and_new_v_tags_route_by_semver() {
        assert_eq!(
            parse_tag("Safe-2.0.2"),
            ("2.0.2".to_string(), UpdatePriority::Safe)
        );
        for tag in ["Stable-2.0.2", "UnStable-2.0.2", "Beta-2.0.2", "v2.0.2"] {
            assert_eq!(
                parse_tag(tag),
                ("2.0.2".to_string(), UpdatePriority::Optional),
                "{tag}"
            );
        }
        assert_eq!(
            parse_tag("v2.210.0-beta.1"),
            ("2.210.0-beta.1".to_string(), UpdatePriority::Optional)
        );
        assert_eq!(
            parse_tag("2.210.0-beta.1"),
            ("2.210.0-beta.1".to_string(), UpdatePriority::Optional)
        );
        assert_eq!(
            parse_tag("Safe-2.211.0-beta.2"),
            ("2.211.0-beta.2".to_string(), UpdatePriority::Safe)
        );

        // 旧前缀 / GitHub prerelease / 新 SemVer suffix 三种测试信号都能分流。
        assert!(release_in_channel("master", "Stable-2.208.0", false, "2.208.0"));
        assert!(!release_in_channel("master", "Beta-2.0.1", false, "2.0.1"));
        assert!(release_in_channel("unstable", "Beta-2.0.1", false, "2.0.1"));
        assert!(release_in_channel("master", "v2.210.0", false, "2.210.0"));
        assert!(!release_in_channel("master", "v2.210.0-beta.1", true, "2.210.0-beta.1"));
        assert!(!release_in_channel("master", "v2.210.0-beta.1", false, "2.210.0-beta.1"));
        assert!(release_in_channel("unstable", "v2.210.0-beta.1", true, "2.210.0-beta.1"));
        assert!(release_in_channel("unstable", "2.210.0-beta.1", true, "2.210.0-beta.1"));
        assert!(release_in_channel("both", "Beta-2.0.1", true, "2.0.1"));
    }
}
