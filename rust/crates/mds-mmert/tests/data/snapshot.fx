float Script : STANDARDSGLOBAL <
    string ScriptClass = "scene";
    string ScriptOrder = "postprocess";
> = 0.8;
float4 Tint = { 1, 0, 0, 1 };
float Depth = 0.125;
texture Work : RENDERCOLORTARGET <
    int Width = 64; int Height = 32; int MipLevels = 1; string Format = "A8R8G8B8";
>;
texture2D Z : RENDERDEPTHSTENCILTARGET <
    int Width = 64; int Height = 32; string Format = "D16";
>;
sampler2D S = sampler_state { Texture = <Work>; MinFilter = POINT; MagFilter = POINT; };

float4 VS(float4 p : POSITION) : POSITION { return p; }
float4 PS() : COLOR0 { return tex2D(S, float2(0.5, 0.5)); }
technique Post < string Script =
    "RenderColorTarget0=Work; RenderDepthStencilTarget=Z;"
    "ClearSetColor=Tint; ClearSetDepth=Depth; Clear=Color; Clear=Depth;"
    "ScriptExternal=Color;"
    "RenderColorTarget0=; RenderDepthStencilTarget=; Pass=Final;";
> {
    pass Final < string Script = "Draw=Buffer;"; > {
        AlphaBlendEnable = FALSE;
        VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 PS();
    }
}
