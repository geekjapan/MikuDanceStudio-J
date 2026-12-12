float Script : STANDARDSGLOBAL <
    string ScriptOutput = "color";
    string ScriptClass = "scene";
    string ScriptOrder = "postprocess";
> = 0.8;

texture ColorMap < string ResourceName = "picture.jpg"; int Width = 64; int Height = 24; >;
texture3D GrayVolume < string ResourceName = "gray.jpg"; int Depth = 2; >;
texture GrayMap < string ResourceName = "gray.jpg"; >;
texture LightMap < string ResourceName = "light.hdr"; int Width = 16; int Miplevels = 5; >;
sampler2D ColorSamp = sampler_state { Texture = <ColorMap>; MinFilter = POINT; MagFilter = POINT; };
sampler3D VolumeSamp = sampler_state { Texture = <GrayVolume>; MinFilter = POINT; MagFilter = POINT; };
sampler2D GraySamp = sampler_state { Texture = <GrayMap>; MinFilter = POINT; MagFilter = POINT; };
sampler2D LightSamp = sampler_state { Texture = <LightMap>; MinFilter = POINT; MagFilter = POINT; MipFilter = POINT; };

struct Output { float4 Pos : POSITION; float2 Tex : TEXCOORD0; };
Output VS(float4 pos : POSITION, float2 uv : TEXCOORD0) {
    Output o;
    o.Pos = pos;
    o.Tex = uv;
    return o;
}
float4 PS(Output i) : COLOR0 {
    if (i.Tex.x < 0.25) return tex2D(ColorSamp, float2(9.5 / 64, 5.5 / 24));
    if (i.Tex.x < 0.375) return tex2D(GraySamp, float2(0.5, 0.5));
    if (i.Tex.x < 0.5) return tex3D(VolumeSamp, float3(0.5, 0.5, 0.75));
    if (i.Tex.x < 0.625) return tex2Dlod(LightSamp, float4(0.03125, 0.5, 0, 0)) * 0.25;
    if (i.Tex.x < 0.75) return tex2Dlod(LightSamp, float4(0.15625, 0.5, 0, 0)) * 0.25;
    return tex2Dlod(LightSamp, float4(0.5, 0.5, 0, 4)) * 0.25;
}

technique FileTextures < string Script = "ScriptExternal=Color; Pass=Final;"; > {
    pass Final < string Script = "Draw=Buffer;"; > {
        AlphaBlendEnable = FALSE; ZEnable = FALSE; ZWriteEnable = FALSE;
        VertexShader = compile vs_3_0 VS();
        PixelShader = compile ps_3_0 PS();
    }
}
