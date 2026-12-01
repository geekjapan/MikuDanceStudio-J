#include "vkd3d_shader_private.h"
#include "cf_flattener.h"
#include <assert.h>

_Static_assert(sizeof(unsigned) == 4 && sizeof(size_t) == 8 && sizeof(void *) == 8,
        "the block-name oracle requires a 64-bit host with 32-bit unsigned");

struct allocation
{
    void *pointer;
    size_t size;
};

static struct allocation allocations[16];
static unsigned last_token, attempt, fail_at;

static unsigned token_for(const void *pointer)
{
    if (!pointer)
        return 0;
    for (unsigned i = 1; i <= last_token; ++i)
        if (allocations[i].pointer == pointer)
            return i;
    abort();
}

static void *allocate(char kind, void *pointer, size_t size)
{
    unsigned old = token_for(pointer);
    unsigned now = old;
    if (++attempt != fail_at)
    {
        assert(size && size <= 256 && last_token + 1 < ARRAY_SIZE(allocations));
        void *p = malloc(size);
        assert(p);
        memset(p, 0xa5, size);
        if (old)
        {
            assert(size >= allocations[old].size);
            memcpy(p, pointer, allocations[old].size);
            free(pointer);
            allocations[old].pointer = NULL;
        }
        now = ++last_token;
        allocations[now] = (struct allocation){p, size};
    }
    printf(" %c:%zu:%u:%u", kind, size, old, now);
    return attempt == fail_at ? NULL : allocations[now].pointer;
}

void *probe_malloc(size_t size)
{
    return allocate('M', NULL, size);
}

void *probe_realloc(void *pointer, size_t size)
{
    return allocate('R', pointer, size);
}

void vkd3d_debug_channel_printf(struct vkd3d_debug_channel *channel, const char *env,
        enum vkd3d_debug_class cls, const char *function, const char *format, ...)
{
    (void)channel;
    (void)env;
    assert(cls == VKD3D_DEBUG_CLASS_ERR);
    char message[128];
    va_list args;
    va_start(args, format);
    int length = vsnprintf(message, sizeof(message), format, args);
    va_end(args);
    assert(length > 0 && (size_t)length < sizeof(message) && message[length - 1] == '\n');
    message[length - 1] = 0;
    printf(" E:%s:%s", function, message);
}

void probe_call(void *state, unsigned block, unsigned kind, unsigned first, unsigned second);
void probe_layout(void);
void probe_report_layout(size_t size, size_t alignment, size_t names, size_t capacity, size_t count)
{
    printf("layout %zu %zu %zu %zu %zu\n", size, alignment, names, capacity, count);
}

static void observe(const struct cf_flattener *state)
{
    printf(" T:%u:%zu:%zu", token_for(state->block_names), state->block_name_count,
            state->block_name_capacity);
    assert(state->block_name_count <= state->block_name_capacity && state->block_name_capacity <= 32);
    for (size_t i = 0; i < state->block_name_count; ++i)
    {
        const char *name = state->block_names[i];
        unsigned token = token_for(name);
        printf(" %u", token);
        if (token)
        {
            const unsigned char *end = memchr(name, 0, allocations[token].size);
            assert(end);
            putchar(':');
            for (const unsigned char *p = (const unsigned char *)name; p <= end; ++p)
                printf("%02x", *p);
        }
    }

    unsigned char untouched[sizeof(const char *)];
    memset(untouched, 0xa5, sizeof(untouched));
    for (size_t i = state->block_name_count; i < state->block_name_capacity; ++i)
        assert(!memcmp(state->block_names + i, untouched, sizeof(untouched)));
}

int main(void)
{
    unsigned row, block, kind, first, second, scripted_failure, reset;
    struct cf_flattener state = {0};
    probe_layout();
    while (scanf("%u%u%u%u%u%u%u", &row, &reset, &block, &kind, &first, &second, &scripted_failure) == 7)
    {
        if (reset)
        {
            for (unsigned i = 1; i <= last_token; ++i)
                free(allocations[i].pointer);
            last_token = 0;
            state = (struct cf_flattener){0};
        }
        fail_at = scripted_failure;
        attempt = 0;
        printf("%u", row);
        probe_call(&state, block, kind, first, second);
        observe(&state);
        putchar('\n');
    }
    assert(feof(stdin));
    for (unsigned i = 1; i <= last_token; ++i)
        free(allocations[i].pointer);
}
