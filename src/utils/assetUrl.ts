// 图片 URL 解析：直接通过后端 `read_image_b64` 读取文件并返回 data URL。
// 不用 asset 协议：asset scope / CSP / dev 与生产的协议差异在多种环境组合下表现不一致，排查成本高；
// 背景图与对话框预览是低频操作，50MB 上限下 base64 的传输开销可接受。

import { invoke } from '@tauri-apps/api/core';

export async function resolveImageUrl(path: string): Promise<string> {
  return await invoke<string>('read_image_b64', { path });
}
