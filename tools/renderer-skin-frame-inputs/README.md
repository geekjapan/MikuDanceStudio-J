# スキニングのフレーム入力と出力の照合

Linux x64 でリポジトリのルートから次を実行する。出力には新しいディレクトリを指定する。

```sh
python3 -I tools/renderer-skin-frame-inputs/test_check.py
python3 -I tools/renderer-skin-frame-inputs/check.py --out out/skin-frames
```

基準は [旧版の実行記録](https://github.com/geekjapan/MikuDanceStudio-J/actions/runs/40499124089) のコミット `58266398a060d0b3bfe15338348724791671ad79`。成果物 12731453703 の ZIP の SHA-256 は `0c97bff096699a1b23f279b62e2eebd7c37658e65920c5e5afd3b41f258d0d23`。ZIP 内の SHA256SUMS.json と照合してから frames/cases.txt、frames/counts.txt、cpp-frames.stdout を reference に保存した。入力3ファイルのハッシュは fixture-read-hashes.json に由来する。

skin.pmm のフレーム 0 と 30 を順に評価する。当時の入力と現在の姿勢、行列、カメラ、モーフの値が同じことを確認し、頂点・輪郭・材質の計576語をビット単位で比較する。旧版独自のボーン作業記録4件は対象外。これだけでは画面の画素や旧版による PMM の姿勢評価の一致は分からない。
