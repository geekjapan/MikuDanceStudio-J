float4x4 Wvp : WORLDVIEWPROJECTION;
float4 D : DIFFUSE < string Object = "Geometry"; >;
texture Body : MATERIALTEXTURE;
float4 VS(float4 p:POSITION):POSITION { return mul(p, Wvp); }
float4 Shift(float4 p:POSITION):POSITION {
    float4 v = mul(p, Wvp);
    v.x += .25 * v.w;
    return v;
}
float4 VertexColor(float4 p:POSITION, out float4 c:COLOR0):POSITION {
    c = float4(.25,.5,.75,1);
    return mul(p, Wvp);
}
float4 Flat():COLOR0 { return float4(0,.5,1,1); }
float4 ZeroAlpha():COLOR0 { return float4(0,1,0,0); }
float4 Tint(float4 c:COLOR0):COLOR0 { return c; }
float4 Spec(float4 c:COLOR1):COLOR0 { return float4(c.rgb,1); }
float4 LitColor(float4 c:COLOR0, float4 s:COLOR1):COLOR0 { return float4(c.rgb+s.rgb,c.a); }
float4 Secondary(float4 p:POSITION, out float4 c0:COLOR0, out float4 c1:COLOR1):POSITION {
    c0=float4(.1,.1,.1,1); c1=float4(.2,.4,.6,1);
    return mul(p,Wvp);
}
float4 UV1(float2 uv:TEXCOORD1):COLOR0 { return float4(uv,0,1); }
float4 Quad(float4 p:POSITION):POSITION { return p; }
technique Omitted { pass P {} }
technique BothNull { pass P { VertexShader=NULL; PixelShader=NULL; } }
technique Pixel { pass P { PixelShader=compile ps_2_0 Tint(); } }
technique ExtraUv { pass P { PixelShader=compile ps_2_0 UV1(); } }
technique Highlight { pass P { PixelShader=compile ps_2_0 Spec(); } }
technique LightSum { pass P { PixelShader=compile ps_2_0 LitColor(); } }
technique DisableSpec { pass P { PixelShader=compile ps_2_0 LitColor(); SpecularEnable=False; } }
technique SelectSpec { pass P { ColorOp[0]=SelectArg1; ColorArg1[0]=Specular; } }
technique VertexBoth { pass P { VertexShader=compile vs_2_0 Secondary(); } }
technique VertexNoSpec { pass P { VertexShader=compile vs_2_0 Secondary(); SpecularEnable=False; } }
technique VertexSpec { pass P {
    VertexShader=compile vs_2_0 Secondary(); ColorOp[0]=SelectArg1; ColorArg1[0]=Specular;
} }
technique RejectZero { pass P { PixelShader=compile ps_2_0 ZeroAlpha(); AlphaBlendEnable=False; } }
technique RejectAll { pass P { PixelShader=compile ps_2_0 Flat(); AlphaFunc=Never; } }
technique AcceptZero { pass P {
    PixelShader=compile ps_2_0 ZeroAlpha(); AlphaBlendEnable=False; AlphaTestEnable=False;
} }
technique Dot { pass P {
    TextureFactor=0xffc83068; ColorOp[0]=DotProduct3; ColorArg1[0]=TFactor; ColorArg2[0]=Diffuse;
    AlphaOp[0]=SelectArg1; AlphaArg1[0]=TFactor;
} }
technique Vertex { pass P { VertexShader=compile vs_2_0 VertexColor(); } }
technique Both { pass P { VertexShader=compile vs_2_0 VS(); PixelShader=compile ps_2_0 Flat(); } }
technique Last { pass P {
    VertexShader=compile vs_2_0 Shift();
    PixelShader=compile ps_2_0 Flat(); PixelShader=NULL;
    TextureFactor=0xffc83068; ColorOp[0]=SelectArg1; ColorArg1[0]=TFactor;
} }
technique Unlit { pass P { Lighting=False; } }
technique NoToon { pass P { ColorOp[0]=Disable; } }
technique NoBase { pass P { ColorOp[1]=Disable; } }
technique Material { pass P {
    Texture[0]=<Body>; ColorOp[0]=SelectArg1; ColorArg1[0]=Texture;
    ColorOp[1]=Disable;
} }
technique NullTexture { pass P { Texture[0]=NULL; } }
technique MaterialAlpha { pass P { MaterialAmbient=float4(.2,.3,.7,1); AlphaBlendEnable=False; } }
technique MaterialRed { pass P {
    MaterialAmbient=float4(.2,.3,.7,1); AlphaBlendEnable=False; AlphaTestEnable=False;
} }
technique MaterialRef { pass P {
    MaterialDiffuse=<D>; MaterialAmbient=float4(.2,.3,.7,1); AlphaBlendEnable=False;
} }
technique Blend { pass P {
    TextureFactor=0x80c83068; ColorOp[0]=SelectArg1; ColorArg1[0]=TFactor;
    AlphaOp[0]=SelectArg1; AlphaArg1[0]=TFactor;
} }
technique NoSeparate { pass P {
    TextureFactor=0x80c83068; ColorOp[0]=SelectArg1; ColorArg1[0]=TFactor;
    AlphaOp[0]=SelectArg1; AlphaArg1[0]=TFactor; SeparateAlphaBlendEnable=False;
} }
technique MaxLast { pass P {
    TextureFactor=0x80c83068; ColorOp[0]=SelectArg1; ColorArg1[0]=TFactor;
    AlphaOp[0]=SelectArg1; AlphaArg1[0]=TFactor; BlendOp=Add; BlendOpAlpha=Max;
} }
technique AddLast { pass P {
    TextureFactor=0x80c83068; ColorOp[0]=SelectArg1; ColorArg1[0]=TFactor;
    AlphaOp[0]=SelectArg1; AlphaArg1[0]=TFactor; BlendOpAlpha=Max; BlendOp=Add;
} }
technique Cutoff { pass P {
    TextureFactor=0x20c83068; ColorOp[0]=SelectArg1; ColorArg1[0]=TFactor;
    AlphaOp[0]=SelectArg1; AlphaArg1[0]=TFactor;
    AlphaTestEnable=True; AlphaRef=128; AlphaFunc=Greater;
} }
technique Screen { pass P < string Script="Draw=Buffer;"; > {
    VertexShader=compile vs_2_0 Quad();
    TextureFactor=0xffc83068; ColorOp[0]=SelectArg1; ColorArg1[0]=TFactor;
} }
technique Culled { pass P < string Script="Draw=Buffer;"; > {
    TextureFactor=0xffc83068; ColorOp[0]=SelectArg1; ColorArg1[0]=TFactor;
} }
technique Projected { pass P < string Script="Draw=Buffer;"; > {
    CullMode=None; TextureFactor=0xffc83068; ColorOp[0]=SelectArg1; ColorArg1[0]=TFactor;
} }
technique Ordered < string Script="Pass=First;Pass=Second;"; > {
    pass First { VertexShader=compile vs_2_0 VS(); PixelShader=compile ps_2_0 Flat(); }
    pass Second { TextureFactor=0xffc83068; ColorOp[0]=SelectArg1; ColorArg1[0]=TFactor; }
}
technique Hidden {}
