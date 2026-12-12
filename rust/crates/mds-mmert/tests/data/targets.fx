float Script : STANDARDSGLOBAL <
    string ScriptOutput = "color";
    string ScriptClass = "scene";
    string ScriptOrder = "postprocess";
> = 0.8;
texture2D Work : RENDERCOLORTARGET <
    int Width = 16;
    int Height = 16;
    // annotation
>;
sampler2D S = sampler_state { Texture = <Work>; MinFilter = POINT; MagFilter = POINT; MipFilter = POINT; };
struct VS_OUT { float4 Pos : POSITION; float2 Tex : TEXCOORD0; };
VS_OUT VS(float4 Pos : POSITION, float2 Tex : TEXCOORD0) {
    VS_OUT o; o.Pos = Pos; o.Tex = Tex; return o;
}
float4 WritePS(VS_OUT i) : COLOR0 {
    float f = frac(i.Tex.x * 8.0) > 0.25;
    return float4(f,1-f,0.25,1);
}
float4 ReadPS(VS_OUT i) : COLOR0 {
    float4 c = tex2Dlod(S, float4(0.035,0.035,0,1));
    return float4(c.rgb,1);
}
technique Post <
    string Script = "ScriptExternal=Color; RenderColorTarget0=Work; Pass=Write; RenderColorTarget0=; Pass=Read;";
> {
    pass Write < string Script = "Draw=Buffer;"; > { AlphaBlendEnable = FALSE; VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 WritePS(); }
    pass Read < string Script = "Draw=Buffer;"; > { VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 ReadPS(); }
}
