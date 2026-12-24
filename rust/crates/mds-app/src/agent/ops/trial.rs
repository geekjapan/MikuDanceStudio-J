//! Operations for the tests of what runs them: a step that works, one that fails, one that panics
//! and one that leaves nothing, and an export that works or panics.

use super::super::export::{Made, Output, Plan};
use super::super::handles::fail;
use super::{export, step, Draft, Export, Fail, Op, Step};
use mds_agent::args;
use mds_agent::args::{Int, INT_MAX};
use mds_agent::error::Code;
use mds_agent::spec::{Model, WritePath};
use mds_doc::retarget::{Edit, Target};
use mds_doc::{Command, GlobalTrack};
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[
    step::<Key>(),
    step::<Fails>(),
    step::<Panics>(),
    step::<Loose>(),
    step::<Bow>(),
    export::<Write>(),
];

args! {
    /// 照明のキーを登録する
    pub struct Key {
        /// フレーム
        frame: Int<0, INT_MAX>,
    }
    /// 指定したモデルがなければ失敗する
    pub struct Fails {
        /// モデル
        model: Option<Model>,
    }
    /// 異常終了する
    pub struct Panics {}
    /// 登録しない値を変える
    pub struct Loose {}
    /// 画面上の姿勢を変える
    pub struct Bow {
        /// モデル
        model: Option<Model>,
    }
    /// ファイルを書く
    pub struct Write {
        /// 書くファイル
        path: WritePath,
        /// 中身を作る前にこのファイルがあれば失敗し、なければ作る
        makes: Option<WritePath>,
        /// 書く途中で異常終了する
        panics: bool = false,
    }
}

fn failed(detail: String) -> Fail {
    let mut e = fail(Code::Internal, "", "試験の操作が失敗しました");
    e.detail = Some(detail);
    e
}

fn apply(draft: &mut Draft, command: Command) -> Result<(), Fail> {
    let edit = Edit::new(command).map_err(|e| failed(e.to_string()))?;
    draft.tx.apply(edit).map_err(failed)
}

impl Step for Key {
    const NAME: &'static str = "trial.key";
    const RETURNS: &'static str = "{}";
    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let at = draft.tx.at(Target::Scene, self.frame as u32);
        at.map_err(failed)?;
        apply(draft, Command::RegisterGlobalKeys(vec![GlobalTrack::Light]))?;
        Ok(json!({}))
    }
}

impl Step for Fails {
    const NAME: &'static str = "trial.fail";
    const RETURNS: &'static str = "{}";
    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        draft.handles.find_model(draft.tx.doc(), &self.model)?;
        Ok(json!({}))
    }
}

impl Step for Panics {
    const NAME: &'static str = "trial.panic";
    const RETURNS: &'static str = "{}";
    fn step(self, _: &mut Draft) -> Result<Value, Fail> {
        panic!("on purpose")
    }
}

impl Step for Loose {
    const NAME: &'static str = "trial.loose";
    const RETURNS: &'static str = "{}";
    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        draft.tx.at(Target::Scene, 5).map_err(failed)?;
        let light = Command::SetLight {
            color: [0.25; 3],
            direction: [0.0, -1.0, 0.0],
        };
        apply(draft, light)?;
        Ok(json!({}))
    }
}

impl Step for Bow {
    const NAME: &'static str = "trial.bow";
    const RETURNS: &'static str = "{}";
    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let model = draft.handles.find_model(draft.tx.doc(), &self.model)?;
        let slot = draft.tx.doc().pmm.models[model].slot;
        let here = draft.tx.here(Some(Target::Model(slot)));
        here.map_err(failed)?;
        apply(draft, Command::SelectBones(vec![1]))?;
        let bent = Command::SetBonePose {
            bone: 1,
            translation: [0.0; 3],
            rotation: [0.0, 0.0, 0.6, 0.8],
        };
        apply(draft, bent)?;
        Ok(json!({}))
    }
}

impl Export for Write {
    const NAME: &'static str = "trial.write";
    const RETURNS: &'static str = "{}";
    fn plan(self, _: &Plan) -> Result<Output, Fail> {
        Ok(Output {
            files: vec![self.path.0.into()],
            overwrite: false,
            project: None,
            make: Box::new(move |_| {
                if let Some(mark) = &self.makes {
                    let made = std::fs::File::create_new(&mark.0);
                    made.map_err(|e| failed(e.to_string()))?;
                }
                Ok(Made {
                    write: Box::new(move |_, pending| {
                        assert!(!self.panics, "on purpose");
                        pending.write(0, |_| Ok(())).map_err(|e| e.to_string())
                    }),
                    result: json!({}),
                })
            }),
        })
    }
}
