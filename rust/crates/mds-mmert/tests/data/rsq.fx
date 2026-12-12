float Script : STANDARDSGLOBAL <
    string ScriptOutput = "color";
    string ScriptClass = "scene";
    string ScriptOrder = "postprocess";
> = 0.8;

float Value = -0.25;

float4 VS(float4 p : POSITION) : POSITION {
    return p;
}

float4 PS() : COLOR0 {
    return float4(sqrt(Value), rsqrt(Value) * 0.125, sqrt(Value * 2) * 0.5, 1);
}

technique Post < string Script = "ScriptExternal=Color; Pass=Final;"; > {
    pass Final < string Script = "Draw=Buffer;"; > {
        VertexShader = compile vs_3_0 VS();
        PixelShader = compile ps_3_0 PS();
    }
}
