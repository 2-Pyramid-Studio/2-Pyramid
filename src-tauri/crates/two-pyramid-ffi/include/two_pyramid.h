/*
 * two-pyramid-ffi — C ABI for 2-Pyramid conversion core.
 *
 * Build: cargo build -p two-pyramid-ffi --release
 * Artifacts: two_pyramid_ffi.dll (Windows), libtwo_pyramid_ffi.so (Linux),
 *            libtwo_pyramid_ffi.dylib (macOS), plus static libs.
 *
 * All JSON strings returned by this API must be freed with tp_string_free().
 * Functions returning `char *` return NULL on failure; call tp_last_error().
 * Invalid UTF-8 or NULL pointer arguments are errors.
 *
 * Request JSON:
 * {
 *   "source": "packs/demo.zip",
 *   "target": "1.21.4",                    // label, pack_format, "bedrock"
 *   "output": {"kind": "zip", "path": "out/demo.zip"},
 *                                          // kind: auto | directory | zip | folder
 *   "options": {                            // all fields optional
 *     "output_naming": "[Name]-[Ver]",       // optional; omitted = read user config
 *     "content": {
 *       "generate_content": true,
 *       "convert_item_definitions": true,
 *       "convert_cit": false,
 *       "delete_cit": false
 *     },
 *     "compat": {
 *       "fix_alpha_layers": false,
 *       "adapt_shaders": true,
 *       "delete_shaders": false,
 *       "run_gui_surgeon": true
 *     },
 *     "metadata": {"write_gen_metadata": true}
 *   }
 * }
 *
 * Batch JSON: {"requests": [<request>, ...]}
 *
 * Progress callback receives a JSON ProgressEvent per callback. The pointer
 * is valid only for the duration of the callback; copy it if you need it later.
 * Callbacks may be invoked concurrently from worker threads.
 *
 * Engine config JSON (all optional):
 * {"resource_dir": "...", "generator_version": "...", "generator_build": "...",
 *  "logging": false}
 * If resource_dir is omitted, this build uses the embedded UImage assets.
 */
#ifndef TWO_PYRAMID_H
#define TWO_PYRAMID_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define TP_API_VERSION 1

typedef struct TpEngine TpEngine;
typedef struct TpCancelToken TpCancelToken;

typedef void (*TpProgressCallback)(const char *event_json, void *user_data);

uint32_t tp_api_version(void);

/* config_json may be NULL or empty for defaults. */
TpEngine *tp_engine_new(const char *config_json);
void tp_engine_free(TpEngine *engine);

/* Each returns a JSON document owned by the caller (free with tp_string_free). */
char *tp_versions(const TpEngine *engine);
char *tp_probe(const TpEngine *engine, const char *source_path);
char *tp_plan(const TpEngine *engine, const char *request_json);
char *tp_convert(const TpEngine *engine,
                 const char *request_json,
                 TpProgressCallback progress,
                 void *user_data,
                 const TpCancelToken *cancel);
char *tp_convert_batch(const TpEngine *engine,
                       const char *batch_json,
                       TpProgressCallback progress,
                       void *user_data,
                       const TpCancelToken *cancel);

/* Cancel token is thread-safe; free only after tp_convert returns. */
TpCancelToken *tp_cancel_token_new(void);
void tp_cancel_token_cancel(TpCancelToken *token);
void tp_cancel_token_free(TpCancelToken *token);

/* Frees a string returned by this library. NULL is safe. */
void tp_string_free(char *value);

/*
 * Thread-local last error; valid until the next error on this thread.
 * Do not pass the returned pointer to tp_string_free.
 */
const char *tp_last_error(void);

/* Same message as {"message":"..."} JSON; caller frees with tp_string_free. */
char *tp_last_error_json(void);

#ifdef __cplusplus
}
#endif

#endif /* TWO_PYRAMID_H */
