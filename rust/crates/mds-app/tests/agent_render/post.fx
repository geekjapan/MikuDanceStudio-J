// Shows the picture through a stamp and a tint. With `Mix` below 1 it keeps the pictures before.
#include "tint.fxsub"
float Script : STANDARDSGLOBAL <
    string ScriptOutput = "color";
    string ScriptClass = "scene";
    string ScriptOrder = "postprocess";
> = 0.8;

float2 ViewportSize : VIEWPORTPIXELSIZE;
float4 ClearColor = { 0.0, 0.0, 0.0, 1.0 };
float ClearDepth = 1.0;

texture2D Now : RENDERCOLORTARGET <
    float2 ViewportRatio = { 1.0, 1.0 };
    string Format = "A8R8G8B8";
    int Miplevels = 1;
>;
sampler2D NowSamp = sampler_state { texture = <Now>; MinFilter = POINT; MagFilter = POINT; };
texture2D NowDepth : RENDERDEPTHSTENCILTARGET <
    float2 ViewportRatio = { 1.0, 1.0 };
    string Format = "D24S8";
>;
texture2D Kept : RENDERCOLORTARGET <
    float2 ViewportRatio = { 1.0, 1.0 };
    string Format = "A16B16G16R16F";
    int Miplevels = 1;
>;
sampler2D KeptSamp = sampler_state { texture = <Kept>; MinFilter = POINT; MagFilter = POINT; };
texture2D Stamp < string ResourceName = "stamp.png"; >;
sampler2D StampSamp = sampler_state { texture = <Stamp>; MinFilter = POINT; MagFilter = POINT; };

struct VS_OUT {
    float4 Pos : POSITION;
    float2 Tex : TEXCOORD0;
};
VS_OUT VS(float4 Pos : POSITION, float2 Tex : TEXCOORD0) {
    VS_OUT o;
    o.Pos = Pos;
    o.Tex = Tex + 0.5 / ViewportSize;
    return o;
}
float4 Keep(VS_OUT i) : COLOR0 { return float4(tex2D(NowSamp, i.Tex).rgb, Mix); }
float4 Show(VS_OUT i) : COLOR0 {
    return float4(tex2D(KeptSamp, i.Tex).rgb * Tint + tex2D(StampSamp, i.Tex).rgb * 0.25, 1.0);
}

technique Post <
    string Script =
        "RenderColorTarget0=Now;"
        "RenderDepthStencilTarget=NowDepth;"
        "ClearSetColor=ClearColor; ClearSetDepth=ClearDepth;"
        "Clear=Color; Clear=Depth;"
        "ScriptExternal=Color;"
        "RenderColorTarget0=Kept;"
        "Pass=Keep;"
        "RenderColorTarget0=; RenderDepthStencilTarget=;"
        "Pass=Show;";
> {
    pass Keep < string Script = "Draw=Buffer;"; > {
        AlphaBlendEnable = TRUE; SrcBlend = SRCALPHA; DestBlend = INVSRCALPHA;
        VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 Keep();
    }
    pass Show < string Script = "Draw=Buffer;"; > {
        AlphaBlendEnable = FALSE;
        VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 Show();
    }
}
