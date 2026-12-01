sampler2D colour_map : register(s3);

float4 scan_pixel(float2 uv : TEXCOORD1, float4 tint : COLOR0, float2 position : VPOS, float face : VFACE) : COLOR0
{
    return tex2D(colour_map, uv) * tint + float4(position, face, 0.0);
}
