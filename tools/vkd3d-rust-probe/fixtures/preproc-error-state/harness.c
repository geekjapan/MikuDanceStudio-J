#include "preproc.h"
#include <assert.h>
#include <limits.h>

void probe_call(struct preproc_ctx *, const struct vkd3d_shader_location *, unsigned int, const char *);
void probe_layout(void);
#ifdef PROBE_RUST
void probe_set_rust_callback(PFN_vkd3d_log);
#endif

void probe_report_layout(const char *name, size_t size, size_t alignment, const size_t *offsets, size_t count)
{
    printf("layout %s %zu %zu", name, size, alignment);
    for (size_t i = 0; i < count; ++i)
        printf(" %zu", offsets[i]);
    putchar('\n');
}

static const struct preproc_ctx *active_context;
static unsigned int reallocations, fail_at;

static void print_hex(const void *data, size_t size)
{
    const unsigned char *bytes = data;
    for (size_t i = 0; i < size; ++i)
        printf("%02x", bytes[i]);
}

void *probe_realloc(void *old, size_t size)
{
    if (active_context)
    {
        bool fail = ++reallocations == fail_at || fail_at == UINT_MAX;
        printf("alloc %zu %u %u\n", size, fail, active_context->error);
        if (fail)
            return NULL;
    }
    return realloc(old, size);
}

static void log_callback(const char *format, va_list args)
{
    char message[4096];
    int size = vsnprintf(message, sizeof(message), format, args);
    assert(size >= 0 && (size_t)size < sizeof(message));

    /* Only the process-dependent thread ID is excluded from trace equality. */
    if (!strcmp(format, "vkd3d:%u:%s:%s:%s ") && !strncmp(message, "vkd3d:", 6))
    {
        char *end = message + 6 + strspn(message + 6, "0123456789");
        if (end > message + 6 && *end == ':')
        {
            size -= end - message - 5;
            memmove(message + 5, end, strlen(end) + 1);
        }
    }

    printf("log %d ", active_context ? active_context->error : -1);
    print_hex(format, strlen(format));
    putchar(' ');
    print_hex(message, size);
    putchar('\n');
}

static void direct(unsigned int kind, const char *argument, unsigned int where, size_t capacity,
        unsigned int fail, enum vkd3d_shader_log_level level)
{
    struct vkd3d_shader_location location = {"name%\xff", 19, 23};
    struct vkd3d_shader_message_context message = {.log_level = level};
    struct preproc_ctx context = {.message_context = &message};
    struct vkd3d_string_buffer *buffer = &message.messages;
    const struct vkd3d_shader_location *loc = where ? &location : NULL;

    if (where == 2)
        location.line = 0;
    if (where == 3)
        location.source_name = NULL;

    buffer->buffer = calloc(1, capacity);
    assert(buffer->buffer);
    buffer->buffer_size = capacity;
    buffer->content_size = 5;
    memcpy(buffer->buffer, "seed|", 6);

    printf("direct %u %u %zu %u %u\n", kind, where, capacity, fail, level);
    active_context = &context;
    reallocations = 0;
    fail_at = fail;
    probe_call(&context, loc, kind, argument);

    assert(buffer->content_size < buffer->buffer_size);
    assert(memchr(buffer->buffer, '\0', buffer->buffer_size));
    printf("state %u %zu %zu ", context.error, buffer->content_size, buffer->buffer_size);
    print_hex(buffer->buffer, buffer->content_size);
    printf(" %zu ", strlen(buffer->buffer));
    print_hex(buffer->buffer, strlen(buffer->buffer) + 1);
    putchar('\n');

    /* Reuse the same buffer and error state after any logging rollback or OOM. */
    fail_at = 0;
    message.log_level = VKD3D_SHADER_LOG_ERROR;
    probe_call(&context, NULL, 1, "reuse");
    assert(buffer->content_size < buffer->buffer_size);
    printf("reuse %u %zu ", context.error, buffer->content_size);
    print_hex(buffer->buffer, buffer->content_size + 1);
    putchar('\n');
    active_context = NULL;
    free(buffer->buffer);
}

static const char included[] = "#include \"missing%\xff.h\"\n";
static const char *root_text;

static int open_include(const char *filename, bool local, const char *parent_data, void *context,
        struct vkd3d_shader_code *out)
{
    assert(context == &root_text);
    printf("open %u %u %u ", local, parent_data == NULL, parent_data == included);
    print_hex(filename, strlen(filename));
    putchar('\n');
    if (strcmp(filename, "nested.h"))
        return VKD3D_ERROR;
    out->code = included;
    out->size = sizeof(included) - 1;
    return VKD3D_OK;
}

static void close_include(const struct vkd3d_shader_code *code, void *context)
{
    assert(context == &root_text);
    assert(code->code == included && code->size == sizeof(included) - 1);
    puts("close");
}

static void public_preprocess(unsigned int kind, const char *text, enum vkd3d_shader_log_level level)
{
    struct vkd3d_shader_preprocess_info preprocess = {
        .type = VKD3D_SHADER_STRUCTURE_TYPE_PREPROCESS_INFO,
        .pfn_open_include = open_include,
        .pfn_close_include = close_include,
        .include_context = &root_text,
    };
    struct vkd3d_shader_compile_info compile = {
        .type = VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO,
        .next = &preprocess,
        .source = {text, strlen(text)},
        .source_type = VKD3D_SHADER_SOURCE_HLSL,
        .target_type = VKD3D_SHADER_TARGET_NONE,
        .log_level = level,
        .source_name = "fixture.hlsl",
    };
    struct vkd3d_shader_code output = {0};
    char *messages = NULL;
    int ret;

    root_text = text;
    printf("public %u %u\n", kind, level);
    ret = vkd3d_shader_preprocess(&compile, &output, &messages);
    printf("result %d %u %zu %u ", ret, !!output.code, output.size, !!messages);
    if (messages)
        print_hex(messages, strlen(messages) + 1);
    putchar(' ');
    if (output.code)
        print_hex(output.code, output.size);
    putchar('\n');
    vkd3d_shader_free_messages(messages);
    vkd3d_shader_free_shader_code(&output);
}

int main(void)
{
    static const char *const shaders[] = {
        "#error\n",
        "#error bytes%\xff\x80X\n",
        "#include \"missing%\xff.h\"\n",
        "#define\n",
        "#include \"nested.h\"\n#error later\n",
        "float4 x;\n",
    };
    char long_operand[257];
    memset(long_operand, 'x', sizeof(long_operand) - 3);
    memcpy(long_operand + sizeof(long_operand) - 3, "%\xff", 3);

    probe_layout();
    vkd3d_shader_set_log_callback(log_callback);
#ifdef PROBE_RUST
    probe_set_rust_callback(log_callback);
#endif
    for (unsigned int level = VKD3D_SHADER_LOG_NONE; level <= VKD3D_SHADER_LOG_ERROR; ++level)
    {
        for (unsigned int kind = 0; kind < 4; ++kind)
            for (unsigned int where = 0; where < 4; ++where)
                direct(kind, "byte%\xff\x80X\0ignored", where, 256, 0, level);

        direct(1, "", 0, 16, 0, level);
        direct(1, long_operand, 1, 6, 0, level);
        direct(1, long_operand, 1, 6, 1, level);
        direct(1, long_operand, 1, 6, 2, level);
        direct(0, NULL, 0, 29, 1, level);
        direct(1, long_operand, 1, 6, UINT_MAX, level);
        for (unsigned int i = 0; i < sizeof(shaders) / sizeof(*shaders); ++i)
            public_preprocess(i, shaders[i], level);
    }
    vkd3d_shader_set_log_callback(NULL);
#ifdef PROBE_RUST
    probe_set_rust_callback(NULL);
#endif
    return 0;
}
