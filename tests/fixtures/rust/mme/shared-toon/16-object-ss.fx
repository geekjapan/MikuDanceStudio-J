float4x4 WVP : WORLDVIEWPROJECTION;
float4 D : DIFFUSE < string Object = "Geometry"; >;
float4 A : AMBIENT < string Object = "Geometry"; >;
float4 E : EMISSIVE < string Object = "Geometry"; >;
float4 LD : DIFFUSE < string Object = "Light"; >;
float4 LA : AMBIENT < string Object = "Light"; >;
float3 L : DIRECTION < string Object = "Light"; >;
bool use_texture;
int Count=1;
int Plain=-1;
int Second=-1;
float4 VS(float4 p:POSITION):POSITION {return mul(p,WVP);}
float4 Shift(float4 p:POSITION):POSITION {float4 v=mul(p,WVP);v.x+=.25*v.w;return v;}
float4 Quad(float4 p:POSITION):POSITION {return p;}
struct V {float4 pos:POSITION;float4 c:COLOR0;float2 uv:TEXCOORD0;};
V Color(float4 p:POSITION,float2 uv:TEXCOORD0){V o;o.pos=mul(p,WVP);o.c=float4(.25,.5,.75,1);o.uv=uv;return o;}
float4 PS():COLOR0 {return float4(0,.5,1,1);}
float4 Tint(float4 c:COLOR0):COLOR0 {return c;}
float4 UV(float2 uv:TEXCOORD0):COLOR0 {return float4(uv,0,1);}
technique PlainT < string MmdPass="object_ss"; string Script="LoopByCount=Count; LoopGetIndex=Plain; Pass=P; LoopEnd=;";  > { pass P { TextureFactor=0xffc83068; ColorOp[0]=SelectArg1; ColorArg1[0]=TFactor; AlphaOp[0]=SelectArg1; AlphaArg1[0]=TFactor; } }
