float Script : STANDARDSGLOBAL <
    string ScriptOutput = "color";
    string ScriptClass = "scene";
    string ScriptOrder = "postprocess";
> = 0.8;
texture2D Work : OFFSCREENRENDERTARGET <
    int Width = 640;
    int Height = 360;
    int MipLevels = 0;
    bool AntiAlias = true;
    float4 ClearColor = { 0, 0, 0, 1 };
    float ClearDepth = 1;
>;
sampler2D S = sampler_state { Texture = <Work>; MinFilter = POINT; MagFilter = POINT; MipFilter = POINT; };
struct VS_OUT { float4 Pos : POSITION; float2 Tex : TEXCOORD0; };
VS_OUT VS(float4 Pos : POSITION, float2 Tex : TEXCOORD0) {
    VS_OUT o; o.Pos = Pos; o.Tex = Tex; return o;
}
float4 ReadPS(VS_OUT i) : COLOR0 {
    float4 c = tex2Dlod(S, float4(i.Tex+float2(0.5/640,0.5/360),0,0));
    return float4(c.rgb,1);
}
technique Post <
    string Script = "ScriptExternal=Color; Pass=Read;";
> {
    pass Read < string Script = "Draw=Buffer;"; > { VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 ReadPS(); }
}
