float Script : STANDARDSGLOBAL <
    string ScriptOutput = "color";
    string ScriptClass = "scene";
    string ScriptOrder = "postprocess";
> = 0.8;
float4 Color = {0.75, 0.5, 0.25, 0.666667};
texture2D Work : RENDERCOLORTARGET < int Width = 2; int Height = 1; string Format = "A2R10G10B10"; >;
float4 Samples[3] : TEXTUREVALUE < string TextureName = "Work"; >;
float4 VS(float4 p : POSITION) : POSITION {return p;}
float4 PS() : COLOR0 {return Samples[0];}
technique Post < string Script = "ScriptExternal=Color; RenderColorTarget0=Work; ClearSetColor=Color; Clear=Color; RenderColorTarget0=; Pass=Final;"; > {
    pass Final < string Script = "Draw=Buffer;"; > { VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 PS(); }
}
