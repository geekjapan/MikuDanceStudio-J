#include "vkd3d_shader.h"

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static uintptr_t expected_frees[64];
static unsigned int pending, released;

void __real_free(void *ptr);

void __wrap_free(void *ptr)
{
    for (unsigned int i = 0; i < pending; ++i)
    {
        if (expected_frees[i] == (uintptr_t)ptr)
        {
            expected_frees[i] = expected_frees[--pending];
            ++released;
            break;
        }
    }
    __real_free(ptr);
}

static void expect_free(const void *ptr)
{
    if (ptr)
    {
        assert(pending < sizeof(expected_frees) / sizeof(*expected_frees));
        expected_frees[pending++] = (uintptr_t)ptr;
    }
}

static void record_signature(FILE *out, const char *kind, const struct vkd3d_shader_signature *signature)
{
    fprintf(out, "%s %u\n", kind, signature->element_count);
    for (unsigned int i = 0; i < signature->element_count; ++i)
    {
        const struct vkd3d_shader_signature_element *element = &signature->elements[i];
        fprintf(out, "%s %s %u %u %u %u\n", kind,
                element->semantic_name ? element->semantic_name : "",
                element->semantic_index, element->register_index, element->sysval_semantic, element->mask);
    }
}

static void expect_signature_free(const struct vkd3d_shader_signature *signature)
{
    expect_free(signature->elements);
    for (unsigned int i = 0; i < signature->element_count; ++i)
        expect_free(signature->elements[i].semantic_name);
}

static void scan(FILE *out, struct vkd3d_shader_code source, const char *profile, const char *entry, bool check_compile)
{
    struct vkd3d_shader_scan_descriptor_info descriptors = {
        .type = VKD3D_SHADER_STRUCTURE_TYPE_SCAN_DESCRIPTOR_INFO,
    };
    struct vkd3d_shader_scan_signature_info signatures = {
        .type = VKD3D_SHADER_STRUCTURE_TYPE_SCAN_SIGNATURE_INFO,
        .next = &descriptors,
    };
    struct vkd3d_shader_hlsl_source_info hlsl = {
        .type = VKD3D_SHADER_STRUCTURE_TYPE_HLSL_SOURCE_INFO,
        .next = &signatures,
        .entry_point = entry,
        .profile = profile,
    };
    struct vkd3d_shader_compile_option option = {
        VKD3D_SHADER_COMPILE_OPTION_API_VERSION, VKD3D_SHADER_API_VERSION_2_1,
    };
    struct vkd3d_shader_compile_info info = {
        .type = VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO,
        .next = &hlsl,
        .source = source,
        .source_type = VKD3D_SHADER_SOURCE_HLSL,
        .target_type = VKD3D_SHADER_TARGET_SPIRV_BINARY,
        .options = &option,
        .option_count = 1,
        .log_level = VKD3D_SHADER_LOG_ERROR,
        .source_name = "scan.hlsl",
    };
    char *messages = NULL;
    int ret = vkd3d_shader_scan(&info, &messages);

    fprintf(out, "status %d\n", ret);
    fprintf(out, "messages %s\n", messages ? messages : "");
    released = 0;
    if (messages)
    {
        expect_free(messages);
        vkd3d_shader_free_messages(messages);
        assert(!pending);
    }
    fprintf(out, "messages_freed %u\n", released);
    record_signature(out, "input", &signatures.input);
    record_signature(out, "output", &signatures.output);
    fprintf(out, "descriptors %u\n", descriptors.descriptor_count);
    for (unsigned int i = 0; i < descriptors.descriptor_count; ++i)
    {
        const struct vkd3d_shader_descriptor_info *descriptor = &descriptors.descriptors[i];
        fprintf(out, "descriptor %u %u %u\n", descriptor->type,
                descriptor->register_index, descriptor->resource_type);
    }

    released = 0;
    expect_signature_free(&signatures.input);
    expect_signature_free(&signatures.output);
    expect_signature_free(&signatures.patch_constant);
    vkd3d_shader_free_scan_signature_info(&signatures);
    assert(!pending);
    fprintf(out, "signature_allocations_freed %u\n", released);

    released = 0;
    expect_free(descriptors.descriptors);
    vkd3d_shader_free_scan_descriptor_info(&descriptors);
    assert(!pending);
    fprintf(out, "descriptor_allocations_freed %u\n", released);

    if (check_compile && ret == VKD3D_OK)
    {
        struct vkd3d_shader_code spirv = {0};
        struct vkd3d_shader_compile_option compile_options[] = {
            option,
            {VKD3D_SHADER_COMPILE_OPTION_DENORMAL_MODE_F16, VKD3D_SHADER_DENORMAL_MODE_ANY},
            {VKD3D_SHADER_COMPILE_OPTION_DENORMAL_MODE_F32, VKD3D_SHADER_DENORMAL_MODE_ANY},
            {VKD3D_SHADER_COMPILE_OPTION_DENORMAL_MODE_F64, VKD3D_SHADER_DENORMAL_MODE_ANY},
        };

        hlsl.next = NULL;
        info.options = compile_options;
        info.option_count = sizeof(compile_options) / sizeof(*compile_options);
        messages = NULL;
        ret = vkd3d_shader_compile(&info, &spirv, &messages);
        if (ret != VKD3D_OK && messages)
            fputs(messages, stderr);
        assert(ret == VKD3D_OK);
        assert(spirv.code && spirv.size >= 20 && !memcmp(spirv.code, "\x03\x02\x23\x07", 4));
        vkd3d_shader_free_shader_code(&spirv);
        vkd3d_shader_free_messages(messages);
    }
}

int main(int argc, char **argv)
{
    FILE *input, *out;
    long size;
    char *data;

    assert(argc == 5);
    input = fopen(argv[1], "rb");
    assert(input && !fseek(input, 0, SEEK_END));
    size = ftell(input);
    assert(size > 0 && !fseek(input, 0, SEEK_SET));
    data = malloc(size);
    assert(data && fread(data, 1, size, input) == (size_t)size && !fclose(input));
    out = fopen(argv[4], "wb");
    assert(out);
    for (unsigned int i = 0; i < 8; ++i)
    {
        fputs("scan\n", out);
        scan(out, (struct vkd3d_shader_code){data, size}, argv[2], argv[3], i == 0);
    }
    assert(!fclose(out));
    free(data);
    return 0;
}
