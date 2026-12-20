// 资源包 I/O 与分析工具。
//
// `io.rs` 解压 / 重打包 / 工作目录清理，`analysis.rs` 只读结构分析，
// `diff.rs` 产物对比（容器级 + 内容级），`version_converter.rs` 是生产转换入口。
// Bedrock 结构转换在 `crate::bedrock_convert`，缩放因子在 crate 根 `crate::scale_factor`。

pub mod analysis;
pub mod diff;
pub mod io;
pub mod version_converter;
