half Strength = 0.5;
half3 Tint = { 0.25, 0.5, 0.75 };
static const half3 Factor = half3(1, 2, 3);
half2x2 Scale = { 1, 2, 3, 4 };
vector<float, 3> V = { 1, 2, 3 };
matrix<float, 2, 2> M = { 3, 4, 5, 6 };
int Mask = (0x1000000 | 1);
int Shifted = 1 << 25;

half4 Shade() : COLOR0 {
    half3 c = Tint * Factor + V;
    return half4(c * Strength, M[0][0] + Scale[0][0]);
}

technique T {
    pass P { PixelShader = compile ps_3_0 Shade(); }
}
