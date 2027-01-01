float Script : STANDARDSGLOBAL <
    string ScriptOutput = "color";
    string ScriptClass = "object";
    string ScriptOrder = "standard";
> = 0.8;
bool Visible : CONTROLOBJECT < string name = "(self)"; >;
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

float4 GroundColor : GROUNDSHADOWCOLOR;
float4 EdgeColor : EDGECOLOR;
float4x4 MatLightViewProj;
float4x4 LV : WORLDVIEWPROJECTION < string Object="Light"; >;
float4x4 World : WORLD;
float4x4 LV0 : VIEW <string Object="Light";>;
float4x4 LP0 : PROJECTION <string Object="Light";>;
float4x4 LVP : VIEWPROJECTION <string Object="Light";>;
float2 VP : VIEWPORTPIXELSIZE;
float4 GroundPS() : COLOR0 {return GroundColor;}
float4 ShiftVS(float4 p : POSITION) : POSITION {float4 v=mul(p,WVP); v.x+=0.125*v.w; return v;}
float4 WhitePS() : COLOR0 {return float4(1,1,1,1);}
float4 BlackPS() : COLOR0 {return float4(0,0,0,1);}
float4 LightVS(float4 p : POSITION) : POSITION {return mul(p,LV);}
float4 FlatVS(float4 p : POSITION) : POSITION {return float4(p.xyz*float3(0.15,0.12,0)+float3(0,-0.5,0.2),1);}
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
