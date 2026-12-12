float Script : STANDARDSGLOBAL <
    string ScriptClass = "scene";
    string ScriptOrder = "postprocess";
> = 0.8;
texture Work : RENDERCOLORTARGET <
    int Width = 64; int Height = 32; int MipLevels = 1; string Format = "A16B16G16R16F";
>;
texture Side : RENDERCOLORTARGET <
    int Width = 64; int Height = 32; int MipLevels = 1; string Format = "A16B16G16R16F";
>;
sampler2D S = sampler_state { Texture = <Work>; MinFilter = POINT; MagFilter = POINT; };
sampler2D T = sampler_state { Texture = <Side>; MinFilter = POINT; MagFilter = POINT; };
float4 VS(float4 p : POSITION) : POSITION { return p; }
float4 PS() : COLOR0 {
    float2 uv = float2(0.5, 0.5);
    return float4(tex2D(S, uv).r - 1, -tex2D(T, uv).g, 0, 1);
}
technique Post < string Script =
    "RenderColorTarget0=Work; RenderColorTarget1=Side; Clear=Color;"
    "ScriptExternal=Color;"
    "RenderColorTarget1=; RenderColorTarget0=; Pass=Final;";
> {
    pass Final < string Script = "Draw=Buffer;"; > {
        AlphaBlendEnable = FALSE;
        VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 PS();
    }
}
