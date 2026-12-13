# Windows host scripts

The current application builds with Cargo in `rust/`. For legacy capture only, use `tools/windows/build.ps1` with the entire checkout at `71cb2391e22196c7fa140c9230370c2a2ccca512`.

Scripts for the Windows lanes on the host that gate G2 names. Copy this
directory to the host, for example to `C:\mds\w2-<id>\scripts`, and run each
script with `powershell -NoProfile -ExecutionPolicy Bypass -File`.

| Script | Use |
|---|---|
| `env.ps1` | Loads VS Build Tools 2022 x64 for the linker, Git, Python and Cargo. |
| `stage.ps1 -Root <checkout>` | Copies the fixture models next to the exe. Run it before a lane opens a PMM. |
| `runtask.ps1 -Script <x.ps1> -Log <x.log> [-Exclusive]` | Runs a script in the console session and reports its full exit code. Returns 0 for success, preserves failures 1 through 255, and maps other failures to 1 so SSH and POSIX callers cannot mistake them for success. Timeout, invalid/missing completion status, and scheduler errors fail the command. GUI and D3D9 lanes need it. Add `-Exclusive` when the script sends keyboard or mouse input. |

Each slice uses its own checkout under `C:\mds\w2-<id>\`, so slices never
share a build tree. `tools/oracle/gui_save.ps1` is an example of a lane that
needs `runtask.ps1 -Exclusive`.

On timeout, the helper attempts `schtasks /End` before cleanup. If that command
fails, the helper fails and retains its exact task registration and wrapper.
Its warning includes the task name, wrapper, log, completion file, and recovery
command. The helper releases its mutex on exit. Confirm that the retained task
has stopped before deleting its registration and wrapper or starting another
exclusive lane.

## D3D9 の機能とセルフシャドウの検査

Windows x64 のリポジトリ直下で実行する。

```powershell
cargo +1.95.0 build --locked --manifest-path rust/Cargo.toml -p mds-app -p mds-d3d9 --bins
python -I tools/oracle/d3d9_capture.py --rust-app --root . --build rust/target/debug --out out/d3d9-capture
```

D3D9 の HAL とソフトウェア頂点処理で MSAA 20 条件を照会し、R32F の読み戻しを検査する。アプリは別プロセスで 0・30 フレームの画像と輪郭の値を出力する。診断用のデバイスとアプリの描画デバイスは別々に選ばれる。両方の出力が揃っても旧版との画素一致は別途確認する。

旧版と比較する場合は保存済みの `MikuDanceStudio.exe` と必要な DLL を置いたディレクトリに `d3d9_capability.exe` をコピーする。その場所を `--build` に指定し、`--rust-app` を外して新しい `--out` で実行する。旧版で DirectSound の確認ダイアログを調べる場合だけ `--observe-recoverable-dialog` を追加する。

旧版の VC90 とオーディオの起動準備に使ったスクリプトは、現在の CI では模擬環境でテストする。以下は旧ジョブの記録である。

## Capture-only VC90 provisioning

`provision_capture_vc90.ps1` runs only in the GitHub-hosted Windows x64 job
with `d3d9-capture` enabled. It does not provision a developer or persistent
Windows host. Generic CI keeps its existing dependency setup.

The helper downloads the fixed Microsoft VC2008 SP1 x64 9.0.30729.6161
package to a unique `RUNNER_TEMP` directory. It requires 5,211,080 bytes,
SHA256 `C5E273A4A16AB4D5471E91C7477719A2F45DDADB76C7F98A38FA5074A6838654`,
and Windows Authenticode `Valid` with signer `Microsoft Corporation` before
execution. The [pinned Microsoft winget manifest](https://raw.githubusercontent.com/microsoft/winget-pkgs/4893071f9898d6275f4cdae5e2ed0af2c474dbde/manifests/m/Microsoft/VCRedist/2008/x64/9.0.30729.6161/Microsoft.VCRedist.2008.x64.installer.yaml)
supplies the fixed URL, hash, and `/qn /norestart /l "<log>"` flags. The
helper does not apply winget's uninstall-previous behavior.

The installer wait is 120 seconds. Timeout cleanup terminates and reaps only
the directly owned process with a further ten-second bound. It never stops
a shared installer service or unrelated process. Exit 3010 records a restart
request, and 1638 records an existing-version conflict. Both fail provisioning.
The helper never reboots, uninstalls, or downgrades a runtime.

`out/d3d9-capture/vc90-provisioning/` retains the download and exact command
receipt, full Authenticode serialization, stdout, stderr, installer-generated
log when available, and installed amd64 CRT/OpenMP XML. `policy.json` records
identities, redirect ranges, target manifests, and target directories. Both
families must redirect requested version `9.0.21022.8` to a present target.
[Microsoft's publisher configuration documentation](https://learn.microsoft.com/en-us/windows/win32/sbscs/publisher-configuration-files)
defines these version redirects. Discovery reads only the exact amd64 VC90 CRT
and OpenMP prefixes in `WinSxS/Manifests` and immediate policy directories in
`WinSxS` and `WinSxS/Policies`. The latter contains version-named `.Policy`
files as documented in [Publisher Configuration](https://learn.microsoft.com/en-us/windows/win32/sbscs/publisher-configuration).
All three bounded enumerations use `-Force` to include Hidden/System entries.
`discovery.json` is saved before XML processing and repeated in `policy.json`.
Each query records its root, filter, file/directory kind, force setting,
existence check, returned physical paths, names, attributes, file sizes, and
any enumeration error. Absent optional stores are allowed; enumeration and
XML errors keep the result `UNPROVEN`, even if compatible candidates exist.
Zero matches do not prove that a package or assembly is globally absent.

The helper checks the asm.v1 policy namespace, manifestVersion 1.0, one definition
identity, and matching reference identities under each direct dependency.
A dependentAssembly can contain multiple non-overlapping redirects. The pinned
Microsoft package has two such redirects, despite the older
[policy schema](https://learn.microsoft.com/en-us/windows/win32/sbscs/publisher-configuration-file-schema)
listing one. Target manifests can contain asm.v2 hashes and XMLDSIG descendants
beneath asm.v1 file elements. These hashes are retained, not verified.
Versions have four decimal components in the range 0–65535, as specified by
[Assembly Versions](https://learn.microsoft.com/en-us/windows/win32/sbscs/assembly-versions).
Malformed records, duplicate or overlapping ranges within one policy, and
conflicting overlapping redirects across copies of the same policy identity and
version fail the gate. Distinct installed policy versions and
identical copies across stores retain separate provenance and XML receipts.
`POLICY_AND_TARGET_PRESENT` reports candidates only. It does not identify the
policy selected by Windows or verify target DLL contents. Missing policy
evidence fails provisioning.
No installer or runtime DLL is copied into application or capture artifacts.

Provisioning never reports application activation success. The existing
`always()` capture still runs after a provisioning failure. Its original
FAIL, SideBySide diagnostics, source/staged closure, process-start receipts,
output validation, and frame/mask thresholds remain authoritative. Policy
presence and installer exit zero cannot replace unchanged-app startup and
rendered output.

In [run 40457568854](https://github.com/geekjapan/MikuDanceStudio-J/actions/runs/40457568854),
the fixed download, Windows trust check, and installer completed successfully
with exit 0. The MSI log recorded OpenMP assembly and policy publication.
The bounded collector retained only CRT 9.0.30729.9635 XML, so its OpenMP
requirement remained `UNPROVEN`. Both unchanged capture commands then started
the application and failed on `Cannot make DirectSound!!`, without the prior
WinError 14001. No frame or edge output was produced. That run did not retain
OpenMP physical paths or attributes. Hidden/System omission is a hypothesis,
not an established cause or installed-layout claim. A new Windows run must
check the discovery repair; audio initialization and rendering remain open.

Run `python -I tools/windows/test_provision_capture_vc90.py` and the same
command with `-O` for local boundary checks. These use fake downloads and
signatures, real stand-in subprocesses, and fixture policy XML. They do not
validate Windows trust, install the package, or exercise native rendering.
Windows-only controls set and verify real Hidden/System attributes on relevant
manifests, policy directories, and policy files in both bounded policy stores.
They also keep malformed relevant XML and missing targets `UNPROVEN`.
Other hosts explicitly skip these attribute controls. Portable dot-hidden policy
files exercise forced file discovery, and an injected enumeration error checks
that otherwise compatible XML cannot turn an incomplete observation into PASS.

The four original XML fixtures in `fixtures/vc90-9.0.30729.6161/` come from
`vc_red.cab` inside the pinned
[Microsoft package](https://download.microsoft.com/download/5/D/8/5D8C65CB-C849-4025-8E95-C3966CAFD8AE/vcredist_x64.exe).
The package SHA256 is `C5E273A4A16AB4D5471E91C7477719A2F45DDADB76C7F98A38FA5074A6838654`.
The CAB SHA256 is `9F218CEFE505A28A589B10F4E7C28AC479ECA159E438012A9666E6F709BCF82F`.
The fixtures retain the original CAB entry names, bytes, encoding, and notices.
The test pins each XML SHA256 and mutates temporary copies for negative controls.
Placing these bytes in fixture WinSxS paths tests discovery. It does not establish
where Windows installs this package.
