# フレーム移動と履歴の確認

モデルモードでカメラ追従がオフのとき、フレーム移動は「元に戻す」(400) を有効にし、「やり直し」(401) を無効にする。履歴が空でも同じ。Ctrl+Z と Ctrl+X はモデルの `undoDirty` と `redoDirty` を見る。モデルを選び直すとボタンもこのフラグに戻る。根拠は `src/window/ui_frame_step.cpp` の `RefreshFrameContext`、`src/app/key_ladder.cpp` の X/Z、`src/window/ui_model_reload.cpp` の `ApplyModelComboSelection`。

`rust` で次を実行する。

```sh
cargo +1.95.0 test --locked -p mds-app --test ui_timeline --test script_cli frame_state
cargo +1.95.0 test --locked -p mds-app --test ui_model tab_keeps_a_typed_frame
cargo +1.95.0 test --locked -p mds-doc --test commands --test script
```

- `crates/mds-app/tests/ui_timeline/frame_state.rs` では、30 枠をすべて戻した後の連続 Undo、ボタンが無効でも使える Ctrl+X、追従時の姿勢、0 からの戻り、99,999 を越えた後の再描画を確認する。
- `crates/mds-app/tests/ui_model/panel_focus.rs` は初期値 31 の現在欄に 100,000 と 9,999,999 を入力し、Tab と Shift+Tab の後も表示と実際のフレームが一致していることを確認する。
- `crates/mds-app/tests/script_cli.rs` では、再生中の 400、401、417、418、419、424 とカメラモードの 424 が無効になり、後続の保存先を変更しないことを確認する。

## 旧版との照合

旧 x64 版と Rust 版の実行ファイルの隣にそれぞれ `tests/fixtures/rust/chain8.pmx` を置く。次を UTF-8 の `frame.txt` に保存し、各実行ファイルに `--mds-script frame.txt out` を渡す。出力先には実行ごとに空のディレクトリを使う。

```text
load model chain8.pmx
frame 5
select bone センター
bone position 2 3 4
step forward
undo
save pmm back.pmm
step back
redo
save pmm unreachable.pmm
```

`back.pmm` の現在フレームは 5。5 行目を `frame 6` に替えると 6 になる。`StepFrame` は移動前、フレーム番号欄の `RefreshAfterFrameApply` は入力反映後の番号と姿勢を保存する。どちらも 9 行目で `control 401 is disabled` と表示して終了値 1 になり、`unreachable.pmm` は作られない。

`frame 100000` はスクリプトの引数検査で拒否される。`frame 99999` の後の `step forward` は 100,000 へ進む。キーボードの試験は egui 内の入力で行い、旧版の実測はスクリプトで押せるボタンと保存結果を対象とする。
