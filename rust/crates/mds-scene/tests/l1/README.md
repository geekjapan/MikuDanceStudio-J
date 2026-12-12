# シーンの L1 トレースを照合する

リポジトリ直下で実行する。通常の照合には Rust だけを使う。

```sh
cargo test --manifest-path rust/Cargo.toml --locked -p mds-scene --test l1_parity
```

`swing600.pmm` と `camera3.pmm` をそれぞれ 3 通りで再生する。
テストは `mds-scene trace` の出力を、このディレクトリにある C++ 版の記録と照合する。
`mds_trace::diff` で各値を比べた後、ファイル全体のバイト一致を確認する。

| 指定 | 出力ファイルの末尾 | 採取位置 |
| --- | --- | --- |
| `--frames 600` | `-600.trace` | 0 から 599 までの整数フレーム |
| `--seconds` | `-seconds.trace` | 下記の 10 時点 |
| `--half-frames 40` | `-half-frames-40.trace` | 0 から 40 まで 0.5 フレーム刻みの 81 時点 |

任意の時刻を調べるときは、秒数を昇順に並べる。出力の先頭列は 0 から始まるサンプル番号。
`--out` を省くと標準出力に書き出す。

```sh
cargo run --manifest-path rust/Cargo.toml --locked -q -p mds-scene -- trace \
    tests/fixtures/rust/camera3.pmm --seconds 0,0.0166667,0.5
```

## 旧 C++ 版の出力を再採取する

元の記録は macOS arm64 で Apple Clang を使って採取した。
次の手順は Linux x86_64 で Git、Bash、Clang、CMake 3.21 以上、Rust を使う。
入力と小数フレーム用ドライバーは移行前のコミットから、
シーン評価器は `next` の固定コミットから別々に展開する。
両方のコミットがローカルに必要になる。出力は一時ディレクトリに保存する。

```bash
set -euo pipefail
driver=8103cfbdc0e8dff051ab98c3f05604d2be07ab03
evaluator=889a902f258b4f3244d211cbc0c945de30e57a7d
work=$(mktemp -d)
echo "$work"
mkdir "$work/scene" "$work/native" "$work/rust"
l1=rust/crates/mds-scene/tests/l1
fixtures=tests/fixtures/rust
git archive "$driver" "$l1/playback_trace.cpp" \
    "$fixtures"/{camera3.pmm,swing600.pmm,chain8.pmd,chain8.pmx,chain8_ik.pmx,morph4.pmx} \
    | tar -xC "$work"
git archive "$evaluator" CMakeLists.txt VERSION cmake res/version.rc.in include src \
    | tar -xC "$work/scene"
cmake -S "$work/scene" -B "$work/build" -DMIKUDANCESTUDIO_FORMATS_ONLY=ON \
    -DBUILD_TESTING=OFF -DCMAKE_CXX_COMPILER=clang++ -DCMAKE_BUILD_TYPE=Release
cmake --build "$work/build" --parallel 2 --target mds_scene_cli
clang++ -std=c++17 -O3 -ffp-contract=off -I"$work/scene/include" "$work/$l1/playback_trace.cpp" \
    "$work/build/libmikudancestudio_formats.a" -o "$work/playback_trace"

times=0,0.0166667,0.5,1.2345,3.3333,7.77,10,19.99,19.9999,25
for stem in swing600 camera3; do
    pmm="$work/$fixtures/$stem.pmm"
    cmp "$pmm" "$fixtures/$stem.pmm"
    native="$work/native/$stem"
    "$work/build/mds_scene_cli" "$pmm" "$work/$stem-roundtrip.pmm" --root "$work/$fixtures" \
        --seconds 0 --trace "$native-600.trace" --frames 600
    "$work/playback_trace" "$pmm" "$native-seconds.trace" --seconds "$times"
    "$work/playback_trace" "$pmm" "$native-half-frames-40.trace" --half-frames 40

    for suffix in 600 seconds half-frames-40; do
        case "$suffix" in
            600) args=(--frames 600) ;;
            seconds) args=(--seconds "$times") ;;
            half-frames-40) args=(--half-frames 40) ;;
        esac
        file="$stem-$suffix.trace"
        cargo run --manifest-path rust/Cargo.toml --locked -q -p mds-scene -- trace \
            "$pmm" "${args[@]}" --out "$work/rust/$file"
        cmp "$work/native/$file" "$l1/$file"
        cmp "$work/native/$file" "$work/rust/$file"
    done
done
```

`mds_scene_cli` はトレース出力後にシーンを編集して再保存する。
`--seconds 0` は再保存時のカメラ補間を避けるための指定で、600 フレームの採取位置には影響しない。
`cmp` がすべて終了コード 0 なら一致している。
