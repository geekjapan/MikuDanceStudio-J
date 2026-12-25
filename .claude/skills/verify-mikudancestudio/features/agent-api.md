# AI エージェントからの操作

`mds-app --agent` の CLI、MCP、API と、`--agent-listen` で開いた画面を、利用者と同じ起動のしかたで確かめる。仕様と例は [AI エージェントから使う](../../../../docs/AGENT_API.md)。操作、許可、応答、文書の例のどれかを変えたら使う。

[共通の準備](../SKILL.md)で `MDS_APP` と `MDS_EVIDENCE` を用意し、同じシェルで続ける。`HOME` を分けるので、利用者の画面の接続先ファイルには触れない。

## 編集、保存、別のプロセスでの確認

```bash
work="$MDS_EVIDENCE/agent"
mkdir -p "$work/out" "$work/home"
cp tests/fixtures/rust/chain8.pmx "$work/miku.pmx"
cp tests/fixtures/rust/script2/expected/scalerange/scaled-chain8.vmd "$work/dance.vmd"
cat > "$work/steps.json" <<JSON
{"steps":[
  {"edit":{"ops":[
    {"op":"model.load","path":"$work/miku.pmx","as":"miku"},
    {"op":"motion.load","path":"$work/dance.vmd","model":"miku"},
    {"op":"camera.set","frame":30,"distance":40}]}},
  {"export":{"ops":[{"op":"project.save","path":"$work/scene.pmm"}]}}]}
JSON
env HOME="$work/home" "$MDS_APP" --agent run "$work/steps.json" --read-root "$work" --write-root "$work" \
  | tee "$work/run.jsonl"
env HOME="$work/home" "$MDS_APP" --agent read --project "$work/scene.pmm" --read-root "$work" \
  --args '{"reads":[{"op":"project.get"},{"op":"camera.get","frame":30}]}' > "$work/read.json"
python3 -I - "$work/read.json" <<'PY'
import json, sys
scene, camera = json.load(open(sys.argv[1], encoding="utf-8"))["results"]
assert [m["model"] for m in scene["models"]] == ["m1"], scene
assert camera["at"]["value"]["distance"] == 40, camera
print("保存した PMM を開き直し、モデルとカメラのキーを確認")
PY
```

同じ手順をもう一度実行すると、前の PMM があるので 2 行目が `OVERWRITE_DENIED`、終了コードが 4 になる。元の PMM は変わらない。

```bash
before=$(sha256sum "$work/scene.pmm")
status=0
env HOME="$work/home" "$MDS_APP" --agent run "$work/steps.json" --read-root "$work" --write-root "$work" \
  > "$work/again.jsonl" || status=$?
test "$status" = 4
grep -q OVERWRITE_DENIED "$work/again.jsonl"
test "$before" = "$(sha256sum "$work/scene.pmm")"
```

## 開いた画面との同時使用

専用の Xvfb で画面を開き、CLI からつなぐ。`openbox`、`xvfb` が要る。

```bash
display="$work/display"
Xvfb -displayfd 3 -screen 0 1280x960x24 3>"$display" 2>/dev/null & xvfb=$!
until test -s "$display"; do sleep 0.1; done
export DISPLAY=":$(cat "$display")"
openbox 2>/dev/null & wm=$!
env HOME="$work/home" "$MDS_APP" --agent-listen "$work/scene.pmm" --read-root "$work" --write-root "$work/out" & app=$!
trap 'kill "$app" "$wm" "$xvfb" 2>/dev/null || true' EXIT
agent() { env HOME="$work/home" "$MDS_APP" --agent "$@"; }
until agent sessions | grep -q '"pid"'; do kill -0 "$app"; sleep 0.2; done
base=$(agent read --live | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["base"])')
agent edit --live --args "{\"base\":\"$base\",\"ops\":[{\"op\":\"camera.set\",\"frame\":30,\"distance\":25}]}" | tee "$work/live.json"
agent read --live --args '{"reads":[{"op":"camera.get","frame":30}]}' | tee "$work/live-read.json"
python3 -I -c 'import json,sys; assert json.load(open(sys.argv[1]))["results"][0]["at"]["value"]["distance"] == 25' "$work/live-read.json"
import -window root "$work/window.png"
```

`window.png` で、下端の状態欄に接続の数と最後の操作が出ていることを目で確かめる（`import` は ImageMagick）。人が触った後の古い `base` が `CONFLICT` になること、「AI の変更を戻す」で値が戻ることも、画面を変えたときは確かめる。

## 配布物と文書の例

[PACKAGING](../../../../docs/PACKAGING.md#展開後の検証)の `smoke.py` が、同梱の `AGENT_API.md` の例をすべて実行する。文書だけを変えたときも、これを通す。操作を足すか変えたときは、`rust/` で網羅の試験を通す。

```bash
(cd rust && cargo test --locked -p mds-app --test agent_coverage && cargo test --locked -p mds-agent)
```

## 判定

- 合格は、別のプロセスで読んだ値と、断られた後のファイルの SHA-256 で決める。応答の `ok` だけで決めない。
- 絵を作る操作は、`NO_GPU` なら `pending` と書く。
- Windows と macOS、実機でしか分からないことは、文書の[実機で未確認](../../../../docs/AGENT_API.md#実機で未確認)の表に従い、実行した結果だけを書く。
