struct In {
    float4 p : POSITION;
    float2 uv : TEXCOORD2;
};
struct Out {
    float4 p : POSITION;
    float2 uv : TEXCOORD1;
};
Out scan_vertex(In input)
{
    Out output;
    output.p = input.p;
    output.uv = input.uv;
    return output;
}
