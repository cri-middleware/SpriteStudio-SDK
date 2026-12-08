/*
 * The converter's C ABI — what an editor plugin drives to turn a `.sspj` into
 * `.ssab` files. `cbindgen` generates `ssconverter.h` from this module and opens it
 * with this text, so it is written for the C or C++ integrator.
 *
 * # Calling convention
 *
 * Both jobs here are asynchronous: `ss_converter_convert` and
 * `ss_converter_scan_dir` return as soon as the worker is spawned, and the
 * caller polls `ss_converter_is_finished`. **A context runs one of them at a
 * time** — see `ss_converter_create`.
 *
 * Every entry point tolerates a null context and returns a safe default rather
 * than dereferencing it, and the conversion and scan entry points run their work
 * inside `catch_unwind`.
 * **That net only exists where the binary was built with unwinding.** This
 * repository's own profiles set `panic = "abort"`, so in the artifacts it ships
 * a panic ends the host process instead of being reported here. Reporting
 * malformed input as an error rather than panicking is therefore what the
 * conversion path is held to; the `catch_unwind` above it is a second line
 * for callers who build with unwinding, not the guarantee.
 *
 * # Strings
 *
 * `ss_converter_version` is the only one that **transfers ownership**; its
 * string must be released with `ss_converter_version_free`. Every other
 * string is **borrowed from the context**, must not be freed, and stays valid
 * only until the call named in its own documentation — usually the next job on
 * that context, or the context's destruction.
 *
 * Every string is UTF-8, both ways. A path passed in is a NUL-terminated UTF-8
 * string: bytes that are not UTF-8 are replaced, so such a path names a
 * different file, which is not found. On Windows, pass UTF-8 rather than the
 * ANSI code page.
 */

#ifndef SSCONVERTER_H
#define SSCONVERTER_H

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * The outcome `ss_converter_get_result` reports.
 */
enum CConverterError
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : int32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  /**
   * The conversion finished and wrote its output.
   */
  Success = 0,
  /**
   * A file could not be read or written.
   */
  ErrorIo = -1,
  /**
   * The `.sspj` or a file it references could not be parsed.
   */
  ErrorSspj = -2,
  /**
   * The project parsed but could not be converted.
   */
  ErrorConversion = -3,
  /**
   * No conversion was ever started on this context.
   */
  ErrorNotYetStarted = -4,
  /**
   * `ss_converter_abort` stopped the conversion.
   */
  ErrorAborted = -5,
  /**
   * A null context, or the worker panicked.
   */
  ErrorUnknown = -99,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum CConverterError CConverterError;
#else
typedef int32_t CConverterError;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

typedef struct Context Context;

typedef void (*LogCallback)(const char*);

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

/**
 * The converter's version string.
 *
 * **The caller owns the returned string** and must hand it to
 * `ss_converter_version_free`. It is the one function here that transfers
 * ownership; every other `*const c_char` this ABI returns is borrowed from a
 * context and must not be freed.
 */
const char *ss_converter_version(void);

/**
 * Release a string from `ss_converter_version`. Null is accepted and ignored.
 * Passing anything else — including a pointer from
 * `ss_converter_scan_result_at` or `ss_converter_get_error` — is undefined.
 */
void ss_converter_version_free(char *s);

/**
 * The `.ssab` schema version this converter writes.
 */
uint32_t ss_converter_ssab_schema_version(void);

/**
 * The `.ssqb` schema version this converter writes.
 */
uint32_t ss_converter_ssqb_schema_version(void);

/**
 * Create a conversion context.
 *
 * **A context runs one job at a time** — a conversion
 * (`ss_converter_convert`) or a directory scan (`ss_converter_scan_dir`).
 * Starting a conversion drops any earlier scan, because `is_running`,
 * `is_finished` and `abort` all answer about whichever job is current. Use two
 * contexts to run a scan and a conversion at once.
 *
 * Release it with `ss_converter_destroy`.
 */
struct Context *ss_converter_create(void);

/**
 * Release a context from `ss_converter_create`. Null is accepted and ignored.
 *
 * Every borrowed pointer taken from this context — the scan results, the error
 * text — dies with it. A job still running is neither stopped nor waited for, and
 * its `callback` keeps being called, so call `ss_converter_abort` and wait for
 * `ss_converter_is_finished` first.
 */
void ss_converter_destroy(struct Context *context);

/**
 * Start converting one `.sspj` into `output_dir`, **on a worker thread**.
 *
 * Returns once the worker is spawned. Poll `ss_converter_is_finished`, then call
 * `ss_converter_get_result` for the outcome and `ss_converter_get_error`
 * for the text when it is not `Success`.
 *
 * If a conversion is still running on this context, this waits for it first; call
 * `ss_converter_abort` and poll `ss_converter_is_finished` before starting another.
 *
 * `callback` is invoked **on the worker thread** with a message that is only
 * valid for the duration of the call; copy anything you keep, and do not touch
 * a UI toolkit from it.
 *
 * Starting a conversion clears this context's previous result, error text and
 * scan — see `ss_converter_create` on one job at a time.
 *
 * A null `sspj` or `output_dir` starts nothing and finishes at once with
 * `ErrorIo`.
 */
void ss_converter_convert(struct Context *ctx,
                          const char *sspj,
                          const char *output_dir,
                          bool embedded,
                          LogCallback callback);

/**
 * Whether this context's current job is still going. The complement of
 * `ss_converter_is_finished` for a job that has started; both are `false` on
 * a context that has never been given one.
 */
bool ss_converter_is_running(struct Context *ctx);

/**
 * Whether this context's current job has run to completion (or was aborted).
 * `false` on a context that has never been given one, so this is "done", not
 * "idle".
 */
bool ss_converter_is_finished(struct Context *context);

/**
 * Ask this context's current job to stop early. Returns immediately — the
 * worker notices at its next checkpoint, so keep polling
 * `ss_converter_is_finished`. An aborted conversion reports `ErrorAborted`.
 */
void ss_converter_abort(struct Context *context);

/**
 * The outcome of the conversion started on this context.
 *
 * **Blocks until the worker finishes**, so call `ss_converter_is_finished`
 * first unless blocking the calling thread is acceptable — on an editor's UI
 * thread it is not.
 *
 * Asking twice is safe and gives the same answer. `ErrorNotYetStarted` means
 * exactly that: no conversion was ever started on this context.
 */
CConverterError ss_converter_get_result(struct Context *context);

/**
 * The failure text behind a non-`Success` `ss_converter_get_result`, as
 * UTF-8 with its length. Either out pointer may be null.
 *
 * Writes a null pointer and a zero length when there is no error — including
 * before `ss_converter_get_result` has been called, which is what fills this
 * in. **The text is borrowed from the context**: do not free it, and do not
 * keep it past the next conversion on that context or the context's own
 * destruction. A null `context` leaves the out pointers untouched.
 */
void ss_converter_get_error(struct Context *context, const char **out_data, uintptr_t *out_len);

/**
 * How many problems the conversion on this context noticed without stopping on
 * them: things that convert but play back differently from how SpriteStudio
 * shows them. Read each with `ss_converter_problem_at`.
 *
 * `ss_converter_get_result` fills them in when the conversion succeeds, so this
 * is 0 before that call, after a conversion that failed, and on a null context.
 */
uintptr_t ss_converter_problem_count(struct Context *ctx);

/**
 * One problem as a line of UTF-8, `[code] pack: part "name": message`, or null
 * when `index` is past `ss_converter_problem_count`. `code` is a short name that
 * stays the same between releases; show the line the way the host shows a
 * warning.
 *
 * **Borrowed from the context** — do not free it. It dies at the next
 * `ss_converter_convert` or `ss_converter_scan_dir` on this context, or the
 * context's own destruction.
 */
const char *ss_converter_problem_at(struct Context *ctx, uintptr_t index);

/**
 * Start scanning `dir` for `.sspj` files, **on a worker thread**.
 *
 * Returns immediately; poll `ss_converter_is_finished`. The three budgets
 * bound the walk — `max_depth` directories deep, `max_entries` entries, and
 * `max_millis` of wall clock; `ss_converter_scan_budget_exceeded` reports
 * whether one of them cut the walk short, in which case the results are partial.
 * `max_millis == 0` means no time limit. A symbolic link to a directory is not
 * followed, unless it is `dir` itself.
 *
 * See `ss_converter_create` on one job at a time: a context scanning is not
 * a context converting.
 *
 * A null `dir` scans nothing, as a directory that does not exist does.
 */
void ss_converter_scan_dir(struct Context *ctx,
                           const char *dir,
                           uint32_t max_depth,
                           uintptr_t max_entries,
                           uint64_t max_millis);

/**
 * Directory entries the scan has looked at so far — progress, not results.
 */
uintptr_t ss_converter_scan_visited(struct Context *ctx);

/**
 * `.sspj` files the scan has found so far, which is what to poll while it runs:
 * the paths themselves are published when it finishes.
 */
uintptr_t ss_converter_scan_found(struct Context *ctx);

/**
 * Whether one of `ss_converter_scan_dir`'s budgets stopped the walk before
 * it reached the end of the tree. The results are still usable; they are just
 * not everything.
 */
bool ss_converter_scan_budget_exceeded(struct Context *ctx);

/**
 * How many `.sspj` paths the scan has, and **the call that publishes them**.
 *
 * Despite the name this rebuilds the context's result strings from the
 * scanner, which is what makes them readable by
 * `ss_converter_scan_result_at` — so call it after `ss_converter_is_finished`,
 * before the first read.
 *
 * **It invalidates every pointer a previous `ss_converter_scan_result_at`
 * handed out.** Read the paths you want, or copy them, before calling this
 * again.
 */
uintptr_t ss_converter_scan_result_count(struct Context *ctx);

/**
 * One `.sspj` path from the scan, as UTF-8, or null when `index` is past the
 * count that `ss_converter_scan_result_count` last reported.
 *
 * **Borrowed from the context** — do not free it. It dies at the next
 * `ss_converter_scan_result_count`, `ss_converter_scan_dir` or
 * `ss_converter_convert` on this context, or the context's own destruction.
 */
const char *ss_converter_scan_result_at(struct Context *ctx, uintptr_t index);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* SSCONVERTER_H */
