// tests/mme_buffer_pass_test.cpp 用の単色パス。
float2 ViewSize : VIEWPORTPIXELSIZE;
float4 VS(float4 p : POSITION) : POSITION { return p; }
float4 PS() : COLOR0 { return float4(0, 1, 0, 1); }
technique T {
    pass P < string Script = "Draw=Buffer;"; > {
        VertexShader = compile vs_3_0 VS();
        PixelShader = compile ps_3_0 PS();
    }
}
