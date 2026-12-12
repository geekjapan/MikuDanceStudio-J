float Script : STANDARDSGLOBAL <
    string ScriptOutput = "color";
    string ScriptClass = "object";
    string ScriptOrder = "standard";
> = 0.8;
int Count = 2;
int Ground = -1;
int Edge = -1;
int Depth = -1;
float4 GroundColor : GROUNDSHADOWCOLOR;
float4 EdgeColor : EDGECOLOR;
float4x4 WVP : WORLDVIEWPROJECTION;
float4x4 LV : WORLDVIEWPROJECTION < string Object = "Light"; >;

float4 VS(float4 p : POSITION) : POSITION { return mul(p, WVP); }
float4 LightVS(float4 p : POSITION) : POSITION { return mul(p, LV); }
float4 Red() : COLOR0 { return float4(1, 0, 0, 1); }
float4 Green() : COLOR0 { return float4(0, 1, 0, 1); }
float4 Blue() : COLOR0 { return float4(0, 0, 1, 1); }
float4 Black() : COLOR0 { return float4(0, 0, 0, 1); }

technique Body < string MmdPass = "object_ss"; > {
    pass P { VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 Green(); }
}
technique Projected < string MmdPass = "shadow";
    string Script = "LoopByCount=Count; LoopGetIndex=Ground; Pass=P; LoopEnd=;";
> {
    pass P { VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 Red(); }
}
technique Outline < string MmdPass = "edge";
    string Script = "LoopByCount=Count; LoopGetIndex=Edge; Pass=P; LoopEnd=;";
> {
    pass P { VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 Blue(); }
}
technique ZPlot < string MmdPass = "zplot";
    string Script = "LoopByCount=Count; LoopGetIndex=Depth; Pass=P; LoopEnd=;";
> {
    pass P { VertexShader = compile vs_3_0 LightVS(); PixelShader = compile ps_3_0 Black(); }
}
