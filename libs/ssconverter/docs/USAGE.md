[**日本語**](./USAGE.ja.md) | [**English**](./USAGE.md)

# libssconverter Integration Guide

`libssconverter` is a C-compatible library for converting SpriteStudio project files (`.sspj`) into runtime-optimized binary formats (`.ssab`, `.ssqb`).
It is designed to be integrated into custom game engines, tools, or development editors for in-process conversion.

## 1. Preparation

### Linking the Library

`libssconverter` is implemented in Rust and is used via its C-API.
Link the static or dynamic library appropriate for your platform to your project. Both, and the header, are in the release's native library archives ([SDK README](../../../README.md#1-download-the-tools-or-libraries)).

- **Windows**: `ssconverter.lib` (static) or `ssconverter.dll` (shared)
- **macOS/Linux**: `libssconverter.a` (static) or `libssconverter.dylib` / `.so` (shared)

Also, add any necessary system libraries for each platform (e.g., pthread, dl).

### Including the Header

Include `ssconverter.h` in your project and include it in your source code.

```cpp
#include "ssconverter.h"
```

## 2. Basic Workflow

The `libssconverter` API is designed to be asynchronous, executing the conversion process in a background thread while the caller monitors completion via polling.

### Creating a Context

Create a `Context` object to manage the conversion process.

```cpp
Context* ctx = ss_converter_create();
```

### Starting the Conversion

Calling `ss_converter_convert` starts a worker thread internally and begins the conversion. This function returns immediately.

```cpp
const char* sspj_path = "C:/Assets/Character.sspj";
const char* output_dir = "C:/Project/Assets/SSAB/";

// Start conversion
// The 4th argument enables embedded output (textures packed into the .ssab); pass false for
// the conventional layout (textures referenced as sibling PNGs).
// The 5th argument is a log callback (nullptr if not needed)
ss_converter_convert(ctx, sspj_path, output_dir, /*embedded=*/false, [](const char* msg) {
    printf("SSConverter: %s\n", msg);
});
```

### Monitoring Progress

In your editor's main loop or frame update function, call `ss_converter_is_finished` to check for completion.

```cpp
void on_update() {
    if (ctx && ss_converter_is_finished(ctx)) {
        // Conversion is complete
        on_conversion_complete(ctx);
        ctx = nullptr;  // destroyed above; stop polling it
    }
}
```

### Retrieving Results and Cleanup

Once the conversion is complete, check the result and destroy the context.

```cpp
void on_conversion_complete(Context* ctx) {
    CConverterError result = ss_converter_get_result(ctx);
    
    if (result == CConverterError::Success) {
        printf("Conversion successful!\n");
        // Things that converted but play back differently from SpriteStudio, one line each.
        // Show them the way your editor shows a warning; they are not failures.
        for (uintptr_t i = 0; i < ss_converter_problem_count(ctx); ++i) {
            printf("Warning: %s\n", ss_converter_problem_at(ctx, i));
        }
    } else {
        // Retrieve error details
        const char* err_msg = nullptr;
        uintptr_t len = 0;
        ss_converter_get_error(ctx, &err_msg, &len);
        if (err_msg) {
            printf("Error: %.*s\n", (int)len, err_msg);
            // The buffer returned by ss_converter_get_error remains valid until the next conversion starts on this Context or ss_converter_destroy is called
        }
    }

    // Destroy the context (required)
    ss_converter_destroy(ctx);
}
```

A successful conversion can still carry problems: things in the project that convert but play back differently from how SpriteStudio shows them, such as a text part set as a mask. `ss_converter_get_result` fills them in, so read them after it. Each line starts with a short code in brackets, `[text-mask]`, that stays the same between releases.

## 3. Advanced Features

### Aborting Conversion

Call `ss_converter_abort` if a long-running process is cancelled by the user.

```cpp
ss_converter_abort(ctx);
```

> **Note**: do not call `ss_converter_destroy` straight after `ss_converter_abort`. Wait for the worker thread to come to a complete stop — keep polling until `ss_converter_is_finished(ctx) == true`, and destroy only then. See the editor-integration best practices below.

## 4. Integrating into an editor, and best practices

Embedding `libssconverter` as an editor extension for a game engine (Godot, Unity and so on) asks for more than converting a single file:

- Recursive batch conversion over several files and directories
- Polling from the editor's main loop, and showing progress
- Stopping safely when the user cancels (pairing `abort` with `destroy` so there is no use-after-free)

For the implementation patterns, and for concrete Godot and Unity code, see the Player Porting Guide:

👉 **[Editor Integration](../../ssruntime/docs/50_features/60_editor_integration.md)**

## 5. Notes

- **Memory Management**: Always destroy contexts created with `ss_converter_create` using `ss_converter_destroy`.
- **Thread Safety**: A `Context` runs one job at a time; while a job is running in its internal thread, do not start another `ss_converter_convert` or `ss_converter_scan_dir` on the same `Context`.
- **Path Format**: It is recommended to use absolute paths when passing them to the library.
