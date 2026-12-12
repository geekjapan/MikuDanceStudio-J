float Script : STANDARDSGLOBAL <
    string ScriptOutput = "color";
    string ScriptClass = "scene";
    string ScriptOrder = "postprocess";
> = 0.8;

float2 ViewportSize : VIEWPORTPIXELSIZE;

float4 VS(float4 p : POSITION, float2 uv : TEXCOORD0, out float4 probe : TEXCOORD0) : POSITION {
    probe = float4(uv, (1 + p.x) * 0.5, (1 - p.y) * 0.5);
    return p;
}

float4 PS(float4 probe : TEXCOORD0) : COLOR0 {
    float4 phase = frac(probe * ViewportSize.xyxy + float4(0.25, 0.75, 0.25, 0.25));
    return float4(phase.xy, max(phase.z, phase.w), 1);
}

technique Post < string Script = "ScriptExternal=Color; Pass=Final;"; > {
    pass Final < string Script = "Draw=Buffer;"; > {
        VertexShader = compile vs_3_0 VS();
        PixelShader = compile ps_3_0 PS();
    }
}
