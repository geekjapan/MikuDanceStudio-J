# パネルとダイアログのキー入力の照合

旧版の比較元は `52b1d2ed72fe07dc93a8afd43ecf60624bbe265c`。アプリに届いた入力とフォーカスの組合せを再生し、選択、登録されたキー、保存ファイル、フォーカスの移動先、画面に表示された数値を確認する。

## Rust での再現

リポジトリのルートから Rust 1.95.0 で実行する。以下の 22 件は OS のウィンドウやキーボードを操作しない。

```sh
cd rust
cargo +1.95.0 test --locked -p mds-app --test ui_model -- input:: panel_focus::
cargo +1.95.0 test --locked -p mds-app --test ui_dialog -- events::
```

試験は `rust/crates/mds-app/tests/` 以下、実装は同じクレートの `src/ui/` 以下にある。egui の `RawInput` にイベントを入れ、実際のウィジェットへのフォーカス指定と表示値の読み出しには同一プロセス内の AccessKit ツリーを使う。入力欄を識別するために画面座標やウィジェット ID の固定値は使わない。

| 旧試験 | Rust の試験と実装 | 判定内容 |
| --- | --- | --- |
| `background_hotkeys_test.cpp` | `ui_model/input.rs` の `background_shortcuts_use_focus_and_panel_state_even_when_minimized`、`mod.rs` の `app_focused` と `keys` | D・A・S、最小化、メインのフォーカス、ビューポートの有効状態、欄の編集中の計 48 通り。D は補正画面、A と S は選択ボーンで判定する。 |
| `input_sequence_test.cpp` | `ui_model/panel_focus.rs` の `focused_controls_keep_paste_and_register_out_of_the_scene`、`mod.rs` の `keys` | 409、410、417、424～426、461、466、478、485、506、511、516、521、561 の各入力先に F と Enter を同時に送る。6 パネルごとにフォーカスがない場合の貼り付け確認と登録も確認する。 |
| `option_dialog_test.cpp` | `ui_dialog/events.rs` の `gravity_edits_and_sliders_update_the_same_axis`、`dialog.rs` の `gravity_body` と `gravity_sync` | 各方向欄で 0.25 を入力して Enter。対応スライダーのみ 25 になる。スライダーに -50 を入れると欄は `-0.50` となり、他軸は変わらない。 |
| 同上 | `order_lists_follow_the_combo_or_the_language_and_keep_distinct_indices`、`order_init` | モデルスロット 7・99 の描画順はモデル選択欄の文字列を使う。計算順は UI の言語に従う。上下移動、OK と取り消しを経ても、もう一方の順序を維持する。 |
| `dialog_order_arrays_test.cpp` | `closing_an_order_workspace_preserves_the_other_draft_and_reopens_from_the_document`、`open_in`、`close`、`ok_accessory` | 片方を閉じても他方の未確定行を残す。アクセサリ 254・7 の交換と改名は OK で初めて反映され、先頭の 7 が選択される。再度開くと確定済みの行から始まる。 |

旧版は 15 項目に対応する子ウィンドウを作り、モデルモードの入力処理に渡す。Rust は照明・アクセサリ・セルフシャドウを表示するカメラモードでも、実際にコピーしたアクセサリとカメラの登録行を使って確認する。並べ替えの作業領域を二つ保持する試験では、アクションを直接呼んで両方の下書きを作る。旧版で二つのモーダル画面を同時に開けると仮定していない。

## 旧版の再現と追加観測

別の作業ディレクトリに比較元を展開する。Windows x64 で、その版の `.github/workflows/windows-build.yml` にある依存関係の準備、`BUILD_TESTING=ON` の構成、Release ビルド、DirectX ランタイムの準備を行う。構成時の出力先が `out/ci/build` の場合は次で 4 本を実行できる。

```powershell
ctest --test-dir out/ci/build -C Release --output-on-failure --no-tests=error -R '^(background_hotkeys|input_sequence|option_dialog|dialog_order_arrays_test)$'
```

次の追試は元の 4 本に含まれない。旧版のテスト用ウィンドウに対して行う。

- `input_sequence_test.cpp` の `KeyboardInputContext` を編集中にし、Ctrl を 3、S を 1 として `ConsumeKeyboardInput` を呼ぶ。メインまたはビューポートが有効な場合だけ保存命令 207 が届く。Rust の `save_keeps_the_edit_focus_exception_but_needs_an_active_window` は一時 PMM の内容を比較する。I はメイン、Alt+Enter と全画面の Esc はビューポートを必要とする。
- `src/app/pump_edit_keys.cpp` の `PumpPanelFocusChain` に対して、子コントロールを `SetFocus` で選び、`tabKeyState=1`、`shiftModifierState=0` または `3` で呼ぶ。`GetDlgCtrlID(GetFocus())` で移動先、`EM_GETSEL` で選択範囲を読む。再生範囲 409～410、選択範囲 425～426、照明 461～466、アクセサリ 478～485、位置・回転 544～549 が循環する。カメラモードは末尾に距離 550 が加わる。485 の正方向は `CommitEditControl` が走るため、モデルとアクセサリを初期化して `g_Block` をテスト対象に設定する。入力 `12.50` は `1.00` に補正され、478 に戻る。
- 同じ方法でボタンとコンボ 408、415、424、449、450、474、475 からの移動、417、506、511、516、521、554、561 から移動しないことを確認する。旧版では両モード合計 154 通りを観測した。Rust の `tab_and_shift_tab_stay_in_the_edit_group` などは表示可能なモードで各経路を確認する。`tab_group`、`tab_to`、`panel_tab` は直前の描画パスでフォーカスのあった欄に対して、移動先を決める。長押しでは再移動しない。
- `res/templates/dialog/dialogs.rc` の描画順、計算順、アクセサリ設定の日英 6 テンプレートを使い、旧版の各ダイアログプロシージャで初期化する。`DM_GETDEFID` の下位ワードは 633。リスト 628、名称 629、件数 635 に `WM_KEYDOWN` の `VK_RETURN` を `IsDialogMessageA` で渡す。ボタン 633 は画面を閉じず、名称は件数欄にフォーカスがあるとき変更しない。`WM_NEXTDLGCTL` で上下ボタンへ移動した場合は 630 または 631 だけが届く。Rust の `accessory_default_button_renames_only_outside_the_count_box` と `enter_on_order_buttons_moves_the_selected_row_without_renaming` は名称と行順を検証する。
- Rust の `dialog::show`、`edit::pass` と `shortcuts_available` は Enter、Esc、Tab、Ctrl+S をモーダル画面の背後へ送らない。`modal_keys_do_not_reach_the_timeline_fullscreen_or_save` と `paste_confirmation_takes_enter_or_escape_without_registering_a_bone` は閉じたパスも検証する。英語名編集が開いているときは `model_panel::can_cycle` が Tab と VK226 によるモデルの切り替えを止める。

## 測定範囲

旧版は Linux x86_64 上で MinGW x64、Wine と Xvfb を使って実行した。入力の 2 本は必要な旧ソースをリンクし、未使用の参照には到達したら異常終了する処理を置いた。ダイアログの追加測定ではタイムラインの描画更新を計数に置き換えた。いずれも実際の Win32 コントロールを使用した。

旧版の背景試験は非前面または最小化を確認してから入力状態を注入する。Rust では `RawInput.focused`、`ViewportInfo.focused`、`ViewportInfo.minimized` に状態を与える。通常のホストで二つのフォーカス値が独立に変化するか、OS が最小化中に物理キーを配信するかは測っていない。プロセス外の入力取得、グローバルフック、OS の権限追加は行わない。ウィンドウハンドルや配列のアドレスは Rust 側の比較対象に含めない。

## 数値の入力と同時に届く Tab

`rapid_text_and_tabs_stay_in_their_fields` は、再生開始欄の全選択後に `15`、Tab、`158`、Shift+Tab を同じ `RawInput` に入れる。表示が一時的に遅れたときも、開始欄は 15、終了欄は 158、最後のフォーカスは開始欄になる。ウィンドウで確認するときは再生開始欄をクリックして Ctrl+A を押し、同じ順で入力する。

`queued_edit_precedes_new_input_and_expires_on_focus_loss` は、Tab の後の貼り付けが次の文字より先に適用されることと、ウィンドウからフォーカスが離れた時点で待機中の操作を破棄することを確認する。
