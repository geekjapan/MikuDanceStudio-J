# Bullet のソルバーとワールドの再生試験

旧版の C++ で採取した入力と出力を保存し、同じ条件で現在の Rust コアを動かす。
検査するのは `solveGroup` の内部状態、ステップをまたぐ作業領域、衝突処理、ワールドの物体登録と運動。
物理計算は Rust が行い、Python はビルド、入出力、比較を担当する。

## 実行

リポジトリ直下から実行する。Python 3.12 の標準ライブラリ、Rust 1.95.0、同じ版の Clippy と
Rust 用のリンカーが必要。新規または空の出力先を指定する。2 行目は通常の再生も含む。

```sh
rustup run 1.95.0 python3 -I tools/bullet-replay/solver/check.py --out-dir out/solver-replay
rustup run 1.95.0 python3 -I tools/bullet-replay/solver/check.py --mutations --out-dir out/solver-mutants
```

`status.json` の `PASS_REPLAY` は通常の再生、`PASS_WITH_MUTATIONS` は追加の変異試験も合格。
`FAIL` の場合は終了コードが非ゼロになる。`commands.json` に実行順と終了コード、各サブディレクトリに標準出力・
標準エラー、`mutations/results.json` に変異ごとの結果を残す。混合ソルバーの内部記録は読みながら
比較し、全体を出力先へ再保存しない。1 系統でも失敗すればその時点で止める。

```sh
rustup run 1.95.0 python3 -I tools/bullet-replay/solver/test_check.py -v
rustup run 1.95.0 python3 -I -O tools/bullet-replay/solver/test_check.py -v
```

この 2 コマンドは検査自体の試験。記録の不足、異常終了、検出できない変異、負のゼロ、NaN の位置や符号、
入力ファイルの差し替え、既存出力の保護などを扱う。`-O` でも判定を有効にするため、Python の `assert` に依存しない。

通常の再生には [Bullet 診断](../../../rust/crates/mds-bullet/tests/diagnostics/README.md) も含む。
`rust/diagnostics.rs` は旧試験と同じ 7 反復の専用コピーで 4 条件の出力を比較する。
他の再生は従来の 10 反復を使う。

## 旧試験との対応

旧ディレクトリ名は `tools/bullet-rust-` と `-check` の間を示す。表の件数は Linux x64 で採取した実数。

| 旧試験と入力の由来 | Rust の実行部 | 照合する記録 | 変異 |
|---|---|---|---:|
| `mixed-solver` の `cases.py` と `oracle.cpp` | `rust/mixed.rs`、`rust/support.rs` | 100 入力を各 2 回。最終 200 行と内部 77,055 イベント | 19 |
| `persistent-solver` の `oracle.cpp` が実際の World から記録した初期速度、物体、接触点、拘束 | `rust/persistent.rs` | 84 ケース、168 ステップ、288 グループ、速度 468 行 | 14 |
| `dispatcher` の `cases.py` と `oracle.cpp`、`mutations.py` の交換例 | `rust/dispatcher.rs` | 867 命令で 3,545 行、追加 19 命令で 187 行。共有する単体法の観測 34 回 | 11 |
| `world-objects` の `main.cpp`、`public.cpp`、`mmd.cpp` | `rust/objects.rs` | 65 時点、478 行。従来の 206 行も抽出して照合 | 11 |
| `world-motion` の `main.cpp`、`public.cpp`、`mmd.cpp` | `rust/motion.rs` | 274 時点、4,748 行。先頭 144 時点の 1,368 行も照合 | 24 |

各実行部は旧試験の Rust ランナーを基にしている。`rust/tests.rs` では既存の
永続ソルバー、ディスパッチャー、登録、運動、接触、DBVT のテストを一緒に走らせる。
採取時の内訳は順に 10、7、9、8、7、8 件。再生はこのディレクトリと
`rust/crates/mds-bullet/src/core`、`rust/crates/mds-bullet/tests`、`rust/crates/mds-crtmath/src` を使う。
DBVT の補助試験と停止性の検査データは `rust/crates/mds-bullet/tests/dbvt` に含まれる。
アドレス順位の検査を 1 件加え、現在は 50 件を実行する。対象 5 系統の旧ディレクトリ、C++ ソース、Cargo のビルド生成物は不要。

- 混合ソルバーではセットアップ、拘束、法線、摩擦、コールバック、書き戻し前後のプール、行、物体、
  接触点を調べる。ケース 96～99 はモード 260 と 4 で、除外される点と質量ゼロの物体の登録時点を区別する。
- 永続ソルバーでは登録 6 順序の先頭 36 ケースに、関節モーターと端点の向き、SIMD とスカラーを組み合わせた
  48 ケースを続ける。旧版の速度だけを物体 ID で引いて入力順に直す。`G`、`BPOOL`、`S`、`JROWS` は
  観測順のまま。2 回目の変換、速度、接触インパルスは Rust の前ステップの結果と照合する。
  この試験の衝突入力は旧版で採取したもの。C++ の未使用スロットの寿命や、ワールド全体の一致は判定しない。
- ディスパッチャーでは `O/P/M/Q/B/L/Z` の順序、所有者、各接触点、速度、ソルバーが借用する配列を比較する。
  旧版の割り当てと解放は通常例で各 126 回、追加例で各 4 回。Rust の観測版は計算に渡した単体法の実引数と
  設定済みのインスタンスをポインターで比較し、観測前後の標準出力の一致も要求する。
- ワールドの入力は公開用と MMD 用の構築手順を Rust 内で実行する。登録試験はフィルター、
  床、回転を含む拘束座標系、モーションステートを扱う。運動試験は構築手順ごとに 4 種類の変換を
  18 時点で比較し、さらに `AP/AM` の各 13 ケースを 5 時点で観測する。観測版の物体数や拘束数を
  旧版と比較し、観測の有無による標準出力の差も検出する。

## ビット比較とホスト

今回の採取元は `83aa3e151c43129ee880976419a4492cdac4a73f` の Ubuntu x64、Clang 18.1.3、
Rust 1.95.0。`data/index.json` にコンパイラー、マクロ、旧チェックのソース一覧の SHA-256、
固定データの SHA-256 を記録した。`data/cases.json.xz` は入力、最終出力、観測記録とホスト別の差、
`data/mixed.trace.xz` は旧 C++ 混合ソルバーの全内部記録を収める。

混合ソルバーの最終出力は全ビット一致する。内部のケース 71、ステップ 1 では
`pool[0].delta_linear` と `delta_angular` に NaN の符号差がある。Linux x64 では
77,055 行のうち 328 行、696 語で旧 C++ が `ffc00000`、Rust が `7fc00000`。
このため `raw_bit_equality` は `false` と表示する。許されるのは記録された行、イベント、語番号、
フィールドと符号の組がすべて同じときだけ。Rust の生 SHA-256 と、その語だけを元の観測値に戻した
C++ の生 SHA-256 の双方を要求する。Linux x64 では加えて旧版と全行を直接照合する。
浮動小数点の許容誤差や NaN 全体の正規化は使わない。

| 旧 CI の環境 | 混合ソルバーの差の語数 | 今回の根拠 |
|---|---:|---|
| `ubuntu-24.04` x64 | 696 | 旧版を再実行。過去の両ハッシュとも一致 |
| `ubuntu-24.04-arm` | 1,948 | Rust の全行と旧版の記録が許容した差だけで一致 |
| `macos-15` ARM64 | 1,948 | Rust の全行と旧版の記録が許容した差だけで一致 |
| `windows-2022` x64 MSVC | 954 | Rust の全行をソースと入力の CRLF を含めて確認 |

過去の比較は旧コミット `83aa3e15` の `tools/bullet-rust-mixed-solver-check/profiles/*-run40426173732-current219.json` の測定
`345f647d6d0693b1a6caf176394d5af43537a441` を使う。Rust の計算元 21 ファイルは当時の
ハッシュ、新規ランナーと補助モジュールは今回のハッシュに固定した。
移植で計算元を変更した場合は、変更ファイルの SHA-256 を LF と CRLF の両方で
`data/index.json` の `mixed_source_updates` に記録し、`common.py` の `INDEX_SHA256` も更新する。
旧版の入力と期待値を含む圧縮記録はそのまま使う。ターゲット、`rustc -vV`、
入力、計算元のいずれかが異なれば失敗する。他の 4 系統は Linux x64 の固定記録を各ホストにも
そのまま要求する。

[4 環境の CI](https://github.com/geekjapan/MikuDanceStudio-J/actions/runs/48980083296) では
`988ce840` の Rust 実行部を各ホストでビルドした。全環境で混合ソルバーの内部記録に上表と同じ差があり、
他の 4 系統は Linux x64 の記録と一致した。既存の Rust 試験 49 件と検査器の試験 17 件も各環境で合格した。
旧 C++ を再実行したのは Linux x64。ほかの 3 環境では保存済みの記録を基準にしている。
手動実行の Linux x64 ジョブでは 79 件の変異試験を加える。

## 変異をどう検出するか

`recipes.json` の 79 個の変異は旧 `mutations.py` または `check.py` の置換に対応する。
各変更箇所が 1 か所に定まることを確認し、出力先の `generated` で別の Rust 実行ファイルを作る。
原本と生成したソースについて、各コマンドの前後およびエラー時にファイル一覧と生の SHA-256 を比較する。
実行ファイルのビルド失敗、異常停止、不完全な記録は検出に数えない。

- 混合の変異は 14 入力、28 解を使い、先に通常版でも抜粋が一致することを確かめる。
  登録関係の 2 変異は各モードを別に実行し、該当ケースのセットアップが最初の差になることも要求する。
- 永続の 10 変異では Rust の該当テストが実際に失敗したことを調べる。関節リセットの 3 変異では
  2 回目の入力との矛盾が起きる前に `--first-step` で正常終了させ、初回速度の違いを
  各 48 件中の登録順 `102` と `120` の 16 件で要求する。残り 1 変異は作業領域の容量差を見る。
- 衝突とワールドの変異では記録末尾まで行順、語数、型と範囲を検査し、そのうえで基準との差を要求する。
  接触点を複製した場合は `L`、単体法をペアごとに作った場合は `SIMPLEX` の違いを個別に確認する。

## 旧版から固定データを再作成する

通常の再生には不要。上記の採取元を LF でチェックアウトした `OLD` と、このディレクトリを含む
チェックアウト `NEW` を用意する。以下は Linux x64 用。旧版のビルドに Clang が必要で、
混合の生記録だけで 1,428,074,763 バイトを 2 本作る。

```sh
set -eu
NEW=$PWD
OLD=/path/to/83aa3e15
D=$(mktemp -d)
export CXX=clang++ PYTHONDONTWRITEBYTECODE=1
cd "$OLD"
for name in mixed-solver persistent-solver dispatcher world-objects world-motion; do
    case "$name" in
        mixed-solver) set -- --mutations ;;
        persistent-solver) set -- ;;
        *) set -- --skip-mutations ;;
    esac
    rustup run 1.95.0 python3 -B "tools/bullet-rust-$name-check/check.py" --out-dir "$D/$name" "$@"
done
rustup run 1.95.0 python3 -B tools/bullet-rust-dispatcher-check/mutations.py \
    --capture-dir "$D/dispatcher" --out-dir "$D/dispatcher/mutations" --only omit-moved-owner-update
cd "$NEW"
rustup run 1.95.0 python3 -I tools/bullet-replay/solver/record.py \
    --old-root "$OLD" --captures "$D" --out-dir "$D/rebuilt"
for file in index.json cases.json.xz mixed.trace.xz; do
    cmp "tools/bullet-replay/solver/data/$file" "$D/rebuilt/$file"
done
```

`record.py` は 5 系統の旧ソース一覧と実ファイルを固定ハッシュで確認し、旧版の通常出力と
観測版の違いも調べる。混合の `native.trace` と `rust.trace` は元のバイト列に復元できる
`.xz` の形でも読める。今回の共有環境ではワールド 2 系統で `unittest discover` の子プロセスだけ
旧版の 240 秒を超えたため、時間制限を 1,200 秒に延長して測定した。テスト内容と比較条件は同じ。

同じ時間切れが生じる場合は、対象のワールド試験だけ上のループ内の実行行を次の呼び出しに置き換える。
途中の出力を再利用せず、新しい `D` から始める。

```sh
rustup run 1.95.0 python3 -B - "$name" --skip-mutations --out-dir "$D/$name" <<'PY'
from pathlib import Path
import runpy
import subprocess
import sys

tool = Path(f"tools/bullet-rust-{sys.argv.pop(1)}-check/check.py").resolve()
sys.argv[0] = str(tool)
sys.path.insert(0, str(tool.parent))
original = subprocess.run

def run(args, *extra, **options):
    if list(args[1:4]) == ["-m", "unittest", "discover"] and options.get("timeout") == 240:
        options["timeout"] = 1200
    return original(args, *extra, **options)

subprocess.run = run
runpy.run_path(str(tool), run_name="__main__")
PY
```
