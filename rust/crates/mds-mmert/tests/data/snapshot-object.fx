float2 ViewportSize : VIEWPORTPIXELSIZE;
float4 VS(float4 p : POSITION) : POSITION { return p; }
struct Outputs { float4 main : COLOR0; float4 side : COLOR1; };
Outputs PS() {
    Outputs o;
    o.main = float4(ViewportSize.x / 320.0, 0, 0, 1);
    o.side = float4(0, -ViewportSize.y / 360.0, 0, 1);
    return o;
}
technique Body < string MmdPass = "object"; string Script = "Pass=Paint;"; > {
    pass Paint < string Script = "Draw=Buffer;"; > {
        AlphaBlendEnable = FALSE;
        VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 PS();
    }
}
