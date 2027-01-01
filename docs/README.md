# 文档索引

Rust 编辑器的构建步骤见项目 [README](../README.md#从源码构建)。运行环境和打包步骤见 [PACKAGING](PACKAGING.md)，版本与发布流程见 [RELEASES](RELEASES.md)。

## 语言 / Languages / 言語

[English](../README.md#english) · [中文](../README.md#中文) · [日本語](../README.md#日本語)

## Rust 兼容性验证的状态

开发与验证于 2027 年 1 月 2 日（日本时间）暂停。[固定对照与恢复步骤](RUST_RECOVERY_COMPARISONS.md)记录实施方对 `41c76297` 的结果、剩余差异和独立验证的进度。[Issue #394](https://github.com/geekjapan/MikuDanceStudio-J/issues/394) 是恢复时的起点。

## Rust 版

| 文档 | 内容 |
|---|---|
| [MMD・Blender 間の形式変換](MMD_INTEROP.md) | PMX、VMD、glTF、GLB、VRM、BVH の変換と往復試験 |
| [Blender 書き出しの検証と音声の仕上げ](MMD_INTEROP_VALIDATION.md) | 本家 MMD 9.32 との画素比較、編集コマの対応、60 fps 動画の音声差し替え |
| [AI エージェントによる動画編集の設計案](MMD_AGENT_STUDIO.md) | 原本保護、Blender・Unreal Engine との連携、構図と編集点の合成試験 |
| [AI エージェントから使う](AGENT_API.md) | CLI・MCP・API の始め方、許可とエラー、93 操作の引数と GUI との対応、残る制限、判断待ちと実機で未確認の一覧 |
| [コミット番号の対応表](COMMIT_RENUMBERING.md) | 作者名の統一で変わった番号のうち、文書・試験・記録が引用しているものの新旧 |
| [持续集成](CI.md) | 各平台的构建、测试与产物 |
| [对照测试](RUST_TEST_PARITY.md) | Rust 测试覆盖的旧版行为和剩余差异 |
| [MME 对照测试](RUST_MME_TEST_PARITY.md) | 效果测试与验证范围 |

## 旧版 C++ 对照资料

| 文档 | 内容 |
|---|---|
| [架构](ARCHITECTURE.md) | 子系统、模块边界与有意保留的兼容偏差 |
| [移植与验证状态](PORTING_STATUS.md) | 旧版验证结果和仍未覆盖的行为 |
| [x64 重建基准](X64_RECONSTRUCTION.md) | 参考二进制身份、证据规则与布局维护方式 |
| [源码格式](FORMATTING.md) | clang-format、VS Code formatter 和批量格式检查命令 |
| [源码重构与数值兼容](reconstruction/source_refactoring.md) | 汇编替换、浮点算序、帧定位和编辑器重构的约束与验证 |
| [D3D9 / D3DX 运行时调查](reconstruction/d3dx_runtime_failure.md) | 历史失败的已知证据、会话环境影响与诊断方法 |

## 历史归档

以下材料保留原分析的时间与适用架构，不代表当前覆盖率。旧源码行号、绝对地址、阶段名称和“已覆盖”结论须重新核对；历史测试结果也不能代替当前测试。

| 记录 | 用途 |
|---|---|
| [2026 年 9—10 月对齐记录](archive/alignment_worklog_2026-09_10.md) | 修复依据、当时的测试结果及未完成验证 |
| [x86 子系统台账](archive/x86/subsystem_ledger.md) | 附件接口与调试绘制的旧地址对应 |
| [x86 数学台账](archive/x86/math_kernel_ledger.md) | Bullet 内联函数与应用数学函数的旧归属分析 |
| [x86 MMDxShow / CRT 台账](archive/x86/mmdxshow_crt_ledger.md) | DirectShow 与编译器运行库代码的旧边界分析 |

维护文档记录仍需遵守的规则；调查记录写明日期、输入、结果和限制。新的修复应更新相关说明，避免重复复制整段源码注释或追加没有结论的流水账。
