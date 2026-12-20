# two-pyramid-ffi

`two-pyramid-core` 的 C ABI 适配层。复杂参数与结果全部走 JSON；C 侧只处理句柄、字符串、进度回调和取消令牌。

## 构建

```bash
cd src-tauri
cargo build -p two-pyramid-ffi --release
```

- Windows：`two_pyramid_ffi.dll` + `two_pyramid_ffi.lib`
- Linux：`libtwo_pyramid_ffi.so`
- macOS：`libtwo_pyramid_ffi.dylib`

头文件：[include/two_pyramid.h](include/two_pyramid.h)

## 最小流程

```c
TpEngine *engine = tp_engine_new(NULL);
if (!engine) {
    fprintf(stderr, "engine: %s\n", tp_last_error());
    return 1;
}

char *probe = tp_probe(engine, "packs/demo.zip");
if (!probe) { /* tp_last_error() */ }
else { puts(probe); tp_string_free(probe); }

const char *request =
  "{\"source\":\"packs/demo.zip\",\"target\":\"1.21.4\","
  "\"output\":{\"kind\":\"zip\",\"path\":\"out/demo.zip\"}}";
char *report = tp_convert(engine, request, NULL, NULL, NULL);
if (!report) { fprintf(stderr, "convert: %s\n", tp_last_error()); }
else { puts(report); tp_string_free(report); }

tp_engine_free(engine);
```

## 进度与取消

```c
static void on_progress(const char *event_json, void *user) {
    // 事件指针只在回调期间有效；需要保存就复制。
    puts(event_json);
}
```

```c
TpCancelToken *token = tp_cancel_token_new();
/* 另一线程：tp_cancel_token_cancel(token); */
char *report = tp_convert(engine, request, on_progress, NULL, token);
tp_cancel_token_free(token);
```

进度回调可能来自并行任务线程，可能并发调用；实现方需要自己串行化再更新 UI。取消是协作式的，只在安全边界生效。

## 约束

- 返回的 `char *` 由 `tp_string_free` 释放；`tp_last_error()` 的指针不要释放。
- 失败时 `tp_convert` / `tp_probe` / `tp_plan` 返回 NULL，用 `tp_last_error()` 或 `tp_last_error_json()` 读取消息。
- `tp_engine_new` 的配置 JSON 支持 `resource_dir`、`generator_version`、`generator_build`、`logging`；生成器信息与日志开关是进程级的。未传 `resource_dir` 时使用编译进库的 UImage 资源（FFI crate 默认启用 `embed-assets`）。
- `tp_plan` 目前只支持 Java 源 / Java 目标；Bedrock 预览会返回错误。
- 该 ABI 不跨 FFI 传播 panic；内部 panic 会转为错误。

## 已验证

用 Python `ctypes` 实际加载 DLL 验证过：`tp_versions` / `tp_probe` / `tp_convert`、进度事件 JSON、预取消返回 `conversion cancelled`。

C ABI 主版本见 `tp_api_version()`（当前为 1）；破坏性变更会递增。独立 CLI 见 `../two-pyramid-cli`；现成 Python 封装见 `../../../bindings/python`。
