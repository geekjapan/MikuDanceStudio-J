//! 変換の途中経過。誰も見ていなければ、知らせは標準エラーに出て、変換は止まらない。
use super::*;
use std::{
    cell::{Cell, RefCell},
    fmt,
    panic::resume_unwind,
    rc::Rc,
    sync::mpsc::{channel, RecvTimeoutError},
    thread,
    time::Duration,
};

/// 大きなデータは、これだけ進むごとに [`check`] を挟む。base64 に区切れる 3 の倍数。
pub(super) const PIECE: usize = 3 << 20;

/// 変換を頼み、途中を見る側。
pub trait Watch {
    fn note(&self, note: Note);
    /// 終わった割合（%）。`true` を返すと、変換は何も書かずにエラーで終わる。
    fn step(&self, percent: u32) -> bool;
}

/// 変換の間に分かったこと。[`fmt::Display`] は CLI の標準エラーの 1 行。
#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    UnknownBone(String),
    UnknownMorph(String),
    /// VMD の照明、影、IK の切替を捨てた。
    LightShadowIkLost,
    /// 書く形式がカメラを持たない。
    CameraLost(String),
    /// PMM のカメラを変換できない理由。
    CameraLeftOut(String),
    CameraResampled,
    /// 画角と距離は extras だけに残る。
    CameraInExtras,
    MaterialsSimplified,
    OtherMorphsLost(usize),
    SdefStored(usize),
    QdefApproximated(usize),
    WeightsMerged(usize),
    WeightSumsStored(usize),
    ProfileRemoved(String),
    PngReduced {
        name: String,
        file: String,
    },
    BvhWritten,
    BvhRead,
    VrmWritten,
    VrmRead,
    ClipChosen(usize),
    NodeSkipped(usize),
    SdefMismatched(usize),
    LooseVertices(usize),
    PositionsOnly(usize),
    NewModel {
        sdef: usize,
    },
    FkRig,
    NoSourceHash,
    TargetNameLost,
    Recorded,
    RepeatedPhysics {
        count: usize,
        examples: Vec<usize>,
        bones: usize,
    },
    RestWeights,
    WithinTolerance {
        before: usize,
        after: usize,
    },
    ByInfluence {
        before: usize,
        after: usize,
    },
    Chosen {
        before: usize,
        after: usize,
    },
    Pinned(usize),
    Bezier(usize),
    Updated {
        bones: usize,
        morphs: usize,
        bezier: bool,
    },
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use Note::*;
        match self {
            UnknownBone(n) => write!(f, "未対応ボーン: {n}"),
            UnknownMorph(n) => write!(f, "未対応モーフ: {n}"),
            LightShadowIkLost => f.write_str("照明・影・IK切替トラックは交換対象外です"),
            CameraLost(format) => write!(f, "{format} はカメラを収録しません"),
            CameraLeftOut(e) => write!(f, "PMM のカメラを除外しました。{e}"),
            CameraResampled => f.write_str("カメラの変更区間を 30 fps で変換。変更区間の画角は整数度へ丸めます"),
            CameraInExtras => f.write_str("カメラの位置・回転を収録。画角アニメーションと中心までの距離は extras.mdsCameraV1 に保存します"),
            MaterialsSimplified => f.write_str("GLBでは材質を近似。IK、付与親、物理設定は保存されません。再生用は --bake を使用してください"),
            OtherMorphsLost(n) => write!(f, "頂点以外のモーフ {n} 件はGLBに保持されません"),
            SdefStored(n) => write!(f, "SDEF {n} 頂点を追加属性に保存。非対応ビューアでは線形スキニングで近似します"),
            QdefApproximated(n) => write!(f, "QDEF {n} 頂点を線形スキニングで近似"),
            WeightsMerged(n) => write!(f, "同じボーンのウェイトを {n} 頂点で合算しました"),
            WeightSumsStored(n) => write!(f, "BDEF4 のウェイト総和を {n} 頂点で追加属性に保存しました"),
            ProfileRemoved(name) => write!(f, "{name} の埋め込み用 PNG から標準 sRGB の iCCP を除きました。画素と元画像は変更していません"),
            PngReduced { name, file } => write!(f, "{name} を 16 bit から 8 bit PNG に変換。元画像は残します。出力 {file}"),
            BvhWritten => f.write_str("BVHは30fpsのボーン動作のみ。モーフ、IK設定、補間曲線は保存されません"),
            BvhRead => f.write_str("BVHは同名・同一レスト骨格を前提に30fpsへ変換します"),
            VrmWritten => f.write_str("VRM 1.0 の基本骨格のみ。Tポーズの自動補正・揺れ物・表情プリセット未対応。利用権と利用条件を確認してください"),
            VrmRead => f.write_str("VRMの許諾設定・揺れ物・表情プリセットはPMXに引き継がれません"),
            ClipChosen(clip) => write!(f, "複数のアニメーションのうち {clip} を使用します"),
            NodeSkipped(id) => write!(f, "ボーン外のノード {id} をスキップ"),
            SdefMismatched(n) => write!(f, "対応するボーンやウェイトが一致しない {n} 頂点は線形スキニングで保持します"),
            LooseVertices(n) => write!(f, "面から参照されない {n} 頂点は元PMXの位置を保持しました"),
            PositionsOnly(n) => write!(f, "元PMXの頂点位置のみ {n} 件更新。法線・UV・材質・モーフなどの編集は反映されません"),
            NewModel { sdef } => write!(f, "新規PMXに SDEF {sdef} 頂点を復元。元のIK・物理・特殊材質は復元されません"),
            FkRig => f.write_str("FK 再生用の複製。全ボーンを表示し、IK・付与・軸制限・物理を無効化しました"),
            NoSourceHash => f.write_str("元VMDのハッシュなし。トラック名で照合します"),
            TargetNameLost => f.write_str("VMD の対象モデル名を安全に保存できないため空欄にします"),
            Recorded => f.write_str("ボーンと表情は記録姿勢を使用。PMM のモデルキーと物理は再評価しません"),
            RepeatedPhysics { count, examples, bones } => write!(f, "記録の要確認箇所が {count} コマあります（先頭最大16件 {examples:?}）。親が回転しても物理ボーン {bones} 本の局所回転が前コマと同じです。記録通りに出力します"),
            RestWeights => f.write_str("評価時刻が多いため、頂点の影響はレスト姿勢で近似します"),
            WithinTolerance { before, after } => write!(f, "ボーンキーを {before} 個から {after} 個に削減。許容差は親基準の入力時刻ごとに評価"),
            ByInfluence { before, after } => write!(f, "ボーンキーを {before} 個から {after} 個に削減。頂点ウェイトと回転半径で配分"),
            Chosen { before, after } => write!(f, "ボーンキーを {before} 個から {after} 個に削減。位置と回転の許容差を満たす区間から選択"),
            Pinned(n) => write!(f, "関節位置の許容差を超えたため {n} キーを固定して再選択"),
            Bezier(n) => write!(f, "Bézier {n} 区間"),
            Updated { bones, morphs, bezier } => write!(
                f,
                "更新ボーン {bones} / 表情 {morphs}、追加キーの補間は{}",
                if *bezier { "線形およびベジェ" } else { "線形" }
            ),
        }
    }
}

thread_local! {
    static IN_FORCE: RefCell<Option<Rc<dyn Watch>>> = const { RefCell::new(None) };
    /// 今の段階が占める範囲と、終わった割合（%）。
    static PART: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
    static DONE: Cell<usize> = const { Cell::new(0) };
}

/// `f` の間、このスレッドの変換を `watch` に見せる。
pub(super) fn enter<R>(watch: Rc<dyn Watch>, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<Rc<dyn Watch>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            IN_FORCE.set(self.0.take());
        }
    }
    let _restore = Restore(IN_FORCE.replace(Some(watch)));
    PART.set((0, 0));
    DONE.set(0);
    f()
}

pub(super) fn tell(note: Note) {
    match IN_FORCE.with_borrow(Clone::clone) {
        Some(watch) => watch.note(note),
        None => eprintln!("{note}"),
    }
}

/// 次の段階に入る。終わると全体の `to` % になる。
pub(super) fn part(to: usize) -> Result<()> {
    PART.set((PART.get().1, to));
    step(0, 1)
}

/// 今の段階の `all` のうち `done` が済んだ。後は [`check`] と同じ。
pub(super) fn step(done: usize, all: usize) -> Result<()> {
    if IN_FORCE.with_borrow(Option::is_none) {
        return Ok(());
    }
    let (from, to) = PART.get();
    DONE.set(from + (to - from) * done.min(all) / all.max(1));
    check()
}

/// 止めるように言われていればエラーを返す。中断から 1 秒以内に止まるよう、重いループは
/// これか [`step`] を挟む。
pub(super) fn check() -> Result<()> {
    IN_FORCE.with_borrow(|watch| {
        let stop = watch.as_ref().is_some_and(|w| w.step(DONE.get() as u32));
        ensure!(!stop, "変換を中断しました");
        Ok(())
    })
}

/// 途中で [`check`] を挟めない処理（画像の復号や圧縮、PMX の組立て）を、別のスレッドで行う。
/// 中断のときは待たずに捨てる。そのスレッドは、頼んだ処理を終えて消える。
pub(super) fn aside<R: Send + 'static>(work: impl FnOnce() -> R + Send + 'static) -> Result<R> {
    if IN_FORCE.with_borrow(Option::is_none) {
        return Ok(work());
    }
    let (done, result) = channel();
    let thread = thread::spawn(move || _ = done.send(work()));
    loop {
        match result.recv_timeout(Duration::from_millis(20)) {
            Ok(made) => return Ok(made),
            Err(RecvTimeoutError::Timeout) => check()?,
            Err(RecvTimeoutError::Disconnected) => resume_unwind(
                thread
                    .join()
                    .expect_err("結果を渡さずに終わるのはパニックだけ"),
            ),
        }
    }
}
