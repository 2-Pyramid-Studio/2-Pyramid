# Python binding

基于 C ABI 的轻量 ctypes 封装；不重新编译内核，直接复用 `two_pyramid_ffi` 动态库。

## 准备

构建 FFI 动态库（在仓库 `src-tauri/` 下）：

```bash
cargo build -p two-pyramid-ffi --release
```

Windows 产物为 `two_pyramid_ffi.dll`；Linux 为 `libtwo_pyramid_ffi.so`；macOS 为 `libtwo_pyramid_ffi.dylib`。

```bash
# 指向动态库
export TWO_PYRAMID_FFI_LIB=/path/to/two_pyramid_ffi.dll

# 或安装本地包后直接 import
python -m pip install -e bindings/python
```

## 使用

```python
from two_pyramid import Engine, CancelToken, TwoPyramidError

with Engine() as engine:
    print(engine.probe("packs/demo.zip"))
    print(len(engine.versions()))

    report = engine.convert(
        {
            "source": "packs/demo.zip",
            "target": "1.21.4",
            "output": {"kind": "zip", "path": "out/demo.zip"},
        },
        on_event=lambda event: print(event["type"]),
    )
    print(report["output"])
```

取消：

```python
with Engine() as engine, CancelToken(engine) as token:
    token.cancel()
    try:
        engine.convert({"source": "packs/demo.zip", "target": "1.21.4"}, cancel=token)
    except TwoPyramidError as error:
        print(error)  # conversion cancelled
```

## 说明

- 请求 / 返回结构与 `two_pyramid.h` 的 JSON 协议一致；`output` 的 `kind` 支持 `auto` / `directory` / `zip` / `folder`。
- 进度回调收到解析后的 dict；回调在转换线程上执行。
- `Engine()` 默认使用 FFI 内嵌的 UImage；也可传 `resource_dir=` 使用自己的资源。
- 资源 / 生成器版本可通过 `Engine(..., generator_version=..., generator_build=...)` 配置（进程级）。
- 当前只提供 Python wrapper；Node 等绑定可在 C ABI 之上继续添加。
