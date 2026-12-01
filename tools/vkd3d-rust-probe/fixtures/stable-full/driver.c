#include "vkd3d_shader.h"
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static FILE *callback_log;
static const char nested[] = "#include \"missing%\xff.h\"\n";

static int open_include(const char *filename, bool local, const char *parent, void *context,
        struct vkd3d_shader_code *out)
{
    assert(local && context == callback_log);
    assert(fprintf(callback_log, "open %d:%s\n", parent == nested, filename) > 0);
    if (strcmp(filename, "nested.h"))
        return VKD3D_ERROR;
    out->code = nested;
    out->size = sizeof(nested) - 1;
    return VKD3D_OK;
}

static void close_include(const struct vkd3d_shader_code *code, void *context)
{
    assert(context == callback_log && code->code == nested && code->size == sizeof(nested) - 1);
    assert(fputs("close\n", callback_log) >= 0);
}

static FILE *open_output(const char *path, const char *suffix)
{
    size_t size = strlen(path) + strlen(suffix) + 1;
    char *name = malloc(size);
    FILE *file;

    assert(name);
    snprintf(name, size, "%s%s", path, suffix);
    file = fopen(name, "wb");
    free(name);
    assert(file);
    return file;
}

static void print_callback(const char *format, va_list args)
{
    char text[8192];
    const char *body = text;
    int size = vsnprintf(text, sizeof(text), format, args);

    assert(size >= 0 && (size_t)size < sizeof(text));
    if (!strcmp(format, "vkd3d:%u:%s:%s:%s "))
    {
        /* Thread IDs differ across the two independently run executables. */
        const char *tid = text + sizeof("vkd3d:") - 1;
        const char *end = tid + strspn(tid, "0123456789");
        assert(end != tid && *end == ':');
        memmove(text + sizeof("vkd3d") - 1, end, strlen(end) + 1);
        size -= end - tid + 1;
    }

    assert(fprintf(callback_log, "%zu:%d:", strlen(format), size) > 0);
    assert(fwrite(format, 1, strlen(format), callback_log) == strlen(format));
    assert(fwrite(body, 1, size, callback_log) == (size_t)size);
}

int main(int argc, char **argv)
{
    enum vkd3d_shader_spirv_extension extensions[] = {VKD3D_SHADER_SPIRV_EXTENSION_KHR_FLOAT_CONTROLS};
    struct vkd3d_shader_spirv_target_info spirv = {
        .type = VKD3D_SHADER_STRUCTURE_TYPE_SPIRV_TARGET_INFO,
        .environment = VKD3D_SHADER_SPIRV_ENVIRONMENT_VULKAN_1_0,
        .extensions = extensions,
        .extension_count = 1,
    };
    struct vkd3d_shader_hlsl_source_info hlsl = {
        .type = VKD3D_SHADER_STRUCTURE_TYPE_HLSL_SOURCE_INFO,
        .entry_point = "main",
    };
    struct vkd3d_shader_compile_option options[] = {
        {VKD3D_SHADER_COMPILE_OPTION_API_VERSION, 21},
    };
    struct vkd3d_shader_compile_info info = {
        .type = VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO,
        .source_type = VKD3D_SHADER_SOURCE_HLSL,
        .options = options,
        .option_count = 1,
        .log_level = VKD3D_SHADER_LOG_ERROR,
        .source_name = "matrix.hlsl",
    };
    struct vkd3d_shader_preprocess_info preprocess = {
        .type = VKD3D_SHADER_STRUCTURE_TYPE_PREPROCESS_INFO,
        .pfn_open_include = open_include,
        .pfn_close_include = close_include,
    };
    struct vkd3d_shader_code out = {0};
    FILE *input, *file;
    char *source, *messages = NULL;
    long size;
    int ret;

    assert(argc == 6 || (argc == 7 && !strcmp(argv[6], "no-float-controls")));
    assert(!strcmp(argv[5], "-"));
    info.target_type = strtol(argv[3], NULL, 10);
    if (info.target_type != VKD3D_SHADER_TARGET_NONE)
    {
        hlsl.profile = argv[2];
        hlsl.next = info.target_type == VKD3D_SHADER_TARGET_SPIRV_BINARY ? &spirv : NULL;
        spirv.extension_count = argc == 6;
        info.next = &hlsl;
    }

    input = fopen(argv[1], "rb");
    assert(input && !fseek(input, 0, SEEK_END));
    size = ftell(input);
    assert(size > 0 && !fseek(input, 0, SEEK_SET));
    source = malloc(size);
    assert(source && fread(source, 1, size, input) == (size_t)size && !fclose(input));
    info.source.code = source;
    info.source.size = size;

    callback_log = open_output(argv[4], ".callback");
    vkd3d_shader_set_log_callback(print_callback);
    if (info.target_type == VKD3D_SHADER_TARGET_NONE)
    {
        preprocess.include_context = callback_log;
        info.next = &preprocess;
        ret = vkd3d_shader_preprocess(&info, &out, &messages);
    }
    else
        ret = vkd3d_shader_compile(&info, &out, &messages);
    vkd3d_shader_set_log_callback(NULL);
    assert(!fclose(callback_log));

    file = open_output(argv[4], ".status");
    assert(fprintf(file, "%d", ret) > 0 && !fclose(file));
    file = open_output(argv[4], ".diagnostics");
    if (messages)
    {
        assert(fwrite(messages, 1, strlen(messages), file) == strlen(messages));
        vkd3d_shader_free_messages(messages);
    }
    assert(!fclose(file));
    file = open_output(argv[4], "");
    if (ret >= 0)
    {
        if (out.code)
            assert(fwrite(out.code, 1, out.size, file) == out.size);
        vkd3d_shader_free_shader_code(&out);
    }
    assert(!fclose(file));
    free(source);
    return 0;
}
