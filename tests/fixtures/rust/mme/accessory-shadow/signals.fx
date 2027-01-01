float Script : STANDARDSGLOBAL <
    string ScriptOutput = "color";
    string ScriptClass = "object";
    string ScriptOrder = "standard";
> = 0.8;
float4x4 WVP : WORLDVIEWPROJECTION;
int Count = 2;
int Plain = -1;
int Lit = -1;
int Edge = -1;
int Depth = -1;
int Ground = -1;
float4 VS(float4 p : POSITION) : POSITION {return mul(p, WVP);}
float4 PlainPS() : COLOR0 {return float4(1, 0, 0, 1);}
float4 LitPS() : COLOR0 {return float4(0, 1, 0, 1);}
float4 EdgePS() : COLOR0 {return float4(0, 0, 1, 1);}
technique TPlain < string MmdPass = "object"; 
    string Script = "LoopByCount=Count; LoopGetIndex=Plain; Pass=P; LoopEnd=;";
> {
    pass P { VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 PlainPS(); }
}
technique TLit < string MmdPass = "object_ss"; 
    string Script = "LoopByCount=Count; LoopGetIndex=Lit; Pass=P; LoopEnd=;";
> {
    pass P { VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 LitPS(); }
}
technique TEdge < string MmdPass = "edge"; 
    string Script = "LoopByCount=Count; LoopGetIndex=Edge; Pass=P; LoopEnd=;";
> {
    pass P { VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 EdgePS(); }
}
technique TDepth < string MmdPass = "zplot"; 
    string Script = "LoopByCount=Count; LoopGetIndex=Depth; Pass=P; LoopEnd=;";
> {
    pass P { VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 PlainPS(); }
}
technique TGround < string MmdPass = "shadow"; 
    string Script = "LoopByCount=Count; LoopGetIndex=Ground; Pass=P; LoopEnd=;";
> {
    pass P { VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 PlainPS(); }
}
