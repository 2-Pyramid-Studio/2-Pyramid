"""Python wrapper for the two-pyramid C ABI.

The native library is loaded with ctypes. Point ``TWO_PYRAMID_FFI_LIB`` at the
built shared library (two_pyramid_ffi.dll / libtwo_pyramid_ffi.so), or pass
``library=`` to :class:`Engine`. JSON in / JSON out matches
``src-tauri/crates/two-pyramid-ffi/include/two_pyramid.h``.
"""

from __future__ import annotations

import ctypes
import json
import os
import sys
from pathlib import Path
from typing import Any, Callable, Iterable, Optional

__all__ = ["Engine", "CancelToken", "TwoPyramidError", "load_library"]

ProgressCallback = Callable[[dict], None]


class TwoPyramidError(RuntimeError):
    """Raised when the FFI returns NULL or reports an error."""


def _default_library_names() -> list[str]:
    if sys.platform.startswith("win"):
        return ["two_pyramid_ffi.dll"]
    if sys.platform == "darwin":
        return ["libtwo_pyramid_ffi.dylib"]
    return ["libtwo_pyramid_ffi.so"]


def load_library(path: Optional[os.PathLike[str] | str] = None) -> ctypes.CDLL:
    """Load the FFI library from *path*, the environment, or the current directory."""
    if path is None:
        path = os.environ.get("TWO_PYRAMID_FFI_LIB")
    if path is not None:
        return ctypes.CDLL(str(path))
    for name in _default_library_names():
        try:
            return ctypes.CDLL(str(Path.cwd() / name))
        except OSError:
            continue
        try:
            return ctypes.CDLL(name)
        except OSError:
            continue
    raise TwoPyramidError(
        "could not locate two_pyramid_ffi; set TWO_PYRAMID_FFI_LIB to the built library"
    )


def _configure(lib: ctypes.CDLL) -> None:
    lib.tp_api_version.restype = ctypes.c_uint32
    lib.tp_engine_new.argtypes = [ctypes.c_char_p]
    lib.tp_engine_new.restype = ctypes.c_void_p
    lib.tp_engine_free.argtypes = [ctypes.c_void_p]
    lib.tp_engine_free.restype = None
    for fn in ("tp_versions", "tp_probe", "tp_plan"):
        getattr(lib, fn).argtypes = [ctypes.c_void_p, ctypes.c_char_p] if fn != "tp_versions" else [ctypes.c_void_p]
        getattr(lib, fn).restype = ctypes.c_void_p
    lib.tp_convert.argtypes = [
        ctypes.c_void_p,
        ctypes.c_char_p,
        ctypes.c_void_p,
        ctypes.c_void_p,
        ctypes.c_void_p,
    ]
    lib.tp_convert.restype = ctypes.c_void_p
    lib.tp_convert_batch.argtypes = lib.tp_convert.argtypes
    lib.tp_convert_batch.restype = ctypes.c_void_p
    lib.tp_cancel_token_new.restype = ctypes.c_void_p
    lib.tp_cancel_token_cancel.argtypes = [ctypes.c_void_p]
    lib.tp_cancel_token_free.argtypes = [ctypes.c_void_p]
    lib.tp_string_free.argtypes = [ctypes.c_void_p]
    lib.tp_last_error.restype = ctypes.c_char_p
    lib.tp_last_error_json.restype = ctypes.c_void_p


class _Native:
    def __init__(self, lib: ctypes.CDLL):
        self.lib = lib
        _configure(lib)

    def take(self, ptr: int) -> Any:
        if not ptr:
            raw = self.lib.tp_last_error()
            raise TwoPyramidError(raw.decode("utf-8", "replace") if raw else "FFI returned NULL")
        try:
            return json.loads(ctypes.string_at(ptr).decode("utf-8"))
        finally:
            self.lib.tp_string_free(ptr)


class CancelToken:
    """Thread-safe cancellation token; close it or use it as a context manager."""

    def __init__(self, engine: "Engine"):
        self._native = engine._native
        self._ptr = self._native.lib.tp_cancel_token_new()

    def cancel(self) -> None:
        if self._ptr:
            self._native.lib.tp_cancel_token_cancel(self._ptr)

    def close(self) -> None:
        if self._ptr:
            self._native.lib.tp_cancel_token_free(self._ptr)
            self._ptr = None

    def __enter__(self) -> "CancelToken":
        return self

    def __exit__(self, *_: object) -> None:
        self.close()

    def __del__(self) -> None:
        try:
            self.close()
        except Exception:
            pass


class Engine:
    """A two-pyramid conversion engine.

    ``resource_dir`` lets the caller supply its own UImage directory. If omitted,
    the embedded UImage assets are used (the FFI crate is built with
    ``embed-assets``).
    """

    def __init__(
        self,
        library: Optional[os.PathLike[str] | str] = None,
        *,
        resource_dir: Optional[os.PathLike[str] | str] = None,
        generator_version: Optional[str] = None,
        generator_build: Optional[str] = None,
        logging: Optional[bool] = None,
    ):
        self._native = _Native(load_library(library))
        config: dict[str, Any] = {}
        if resource_dir is not None:
            config["resource_dir"] = str(resource_dir)
        if generator_version is not None:
            config["generator_version"] = generator_version
        if generator_build is not None:
            config["generator_build"] = generator_build
        if logging is not None:
            config["logging"] = logging
        raw = json.dumps(config).encode("utf-8") if config else None
        self._ptr = self._native.lib.tp_engine_new(raw)
        if not self._ptr:
            raise TwoPyramidError(
                (self._native.lib.tp_last_error() or b"engine creation failed").decode(
                    "utf-8", "replace"
                )
            )

    @property
    def api_version(self) -> int:
        return int(self._native.lib.tp_api_version())

    def versions(self) -> list[dict]:
        return self._native.take(self._native.lib.tp_versions(self._ptr))

    def probe(self, source: os.PathLike[str] | str) -> dict:
        return self._native.take(
            self._native.lib.tp_probe(self._ptr, str(source).encode("utf-8"))
        )

    def plan(self, request: dict | str) -> dict:
        raw = request if isinstance(request, str) else json.dumps(request)
        return self._native.take(
            self._native.lib.tp_plan(self._ptr, raw.encode("utf-8"))
        )

    def _convert(
        self,
        function: str,
        payload: dict,
        on_event: Optional[ProgressCallback],
        cancel: Optional[CancelToken],
    ) -> dict:
        callback = None
        callback_type = None
        if on_event is not None:
            callback_type = ctypes.CFUNCTYPE(None, ctypes.c_char_p, ctypes.c_void_p)

            @callback_type
            def _callback(event_json: bytes, _user: int) -> None:
                on_event(json.loads(event_json.decode("utf-8")))

            callback = ctypes.cast(_callback, ctypes.c_void_p)
        cancel_ptr = cancel._ptr if cancel is not None else None
        raw = json.dumps(payload).encode("utf-8")
        fn = getattr(self._native.lib, function)
        return self._native.take(fn(self._ptr, raw, callback, None, cancel_ptr))

    def convert(
        self,
        request: dict,
        on_event: Optional[ProgressCallback] = None,
        cancel: Optional[CancelToken] = None,
    ) -> dict:
        return self._convert("tp_convert", request, on_event, cancel)

    def convert_batch(
        self,
        requests: Iterable[dict],
        on_event: Optional[ProgressCallback] = None,
        cancel: Optional[CancelToken] = None,
    ) -> dict:
        return self._convert(
            "tp_convert_batch", {"requests": list(requests)}, on_event, cancel
        )

    def close(self) -> None:
        if getattr(self, "_ptr", None):
            self._native.lib.tp_engine_free(self._ptr)
            self._ptr = None

    def __enter__(self) -> "Engine":
        return self

    def __exit__(self, *_: object) -> None:
        self.close()

    def __del__(self) -> None:
        try:
            self.close()
        except Exception:
            pass
