float Script : STANDARDSGLOBAL <
    string ScriptOutput = "color";
    string ScriptClass = "object";
    string ScriptOrder = "standard";
> = 0.8;
float4x4 WVP : WORLDVIEWPROJECTION;
int Count = 2;
int Plain = -1;
int Lit = -1;

float4 VS(float4 p : POSITION) : POSITION { return mul(p, WVP); }
float4 PlainPS() : COLOR0 { return float4(1, 0, 0, 1); }
float4 LitPS() : COLOR0 { return float4(0, 1, 0, 1); }

technique Regular < string MmdPass = "object";
    string Script = "LoopByCount=Count; LoopGetIndex=Plain; Pass=P; LoopEnd=;";
> {
    pass P { VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 PlainPS(); }
}
technique WithSelfShadow < string MmdPass = "object_ss";
    string Script = "LoopByCount=Count; LoopGetIndex=Lit; Pass=P; LoopEnd=;";
> {
    pass P { VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 LitPS(); }
}
