//! Pictures: their size and the files that one is written to. What they show is in
//! `tests/agent_render`.

use super::ac10::program;
use super::{Case, Elsewhere, Scratch};
use base64::{engine::general_purpose::STANDARD, Engine};
use mds_agent::rpc::Verb;
use serde_json::{json, Value};

pub const ELSEWHERE: &[Elsewhere] = &[];

pub const CASES: &[Case] = &[
    Case {
        rows: &["menu:212", "dlg:IDD_SCREEN_SIZE"],
        fields: &["IDD_SCREEN_SIZE:621", "IDD_SCREEN_SIZE:622"],
        args: r#"{"op":"render.size","width":1920,"height":1080}"#,
        check: |out| {
            assert_eq!(
                (&out["changed"], &out["render_size"]),
                (&json!(true), &json!([1920, 1080]))
            );
        },
        ..Case::EDIT
    },
    Case {
        args: r#"{"op":"render.size","height":1080}"#,
        before: &[r#"{"op":"render.size","width":720,"height":1280}"#],
        check: |out| assert_eq!(out["render_size"], json!([720, 1080])),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:276"],
        verb: Verb::Export,
        args: r#"{"op":"image.save","path":"{dir}/shot.png","camera":"live","effects":false,"allow_missing":true}"#,
        check: |out| {
            assert_eq!(
                (&out["format"], &out["frame"], &out["physics"]),
                (&json!("png"), &json!(0), &json!("live"))
            );
            assert_eq!(
                (&out["camera"], &out["effects"]),
                (&json!("live"), &json!(false))
            );
            assert_eq!(out["missing_files"], json!(["chain.png"]));
        },
        ..Case::EDIT
    },
];

/// The same picture from the command line, a list of steps, the API and MCP. With `--out` it is
/// in a file, and no file is written over.
#[test]
fn a_picture_goes_the_way_of_its_caller() {
    let scratch = Scratch::new("pictures", &["swing600.pmm", "chain8*", "morph4.pmx"]);
    let project = scratch.0.join("swing600.pmm");
    let (path, dir) = (project.to_str().unwrap(), scratch.0.to_str().unwrap());
    let asked = json!({ "frames": [0, 7], "size": 256 });
    let run = |mode: &str, more: &[&str], input: &str| {
        let there = ["--project", path, "--read-root", dir];
        let args = [&["--agent", mode], more, &there].concat();
        let args: Vec<_> = args.into_iter().map(String::from).collect();
        program(&args, input)
    };
    let one = asked.to_string();
    let (line, code) = run("render", &["--args", &one], "");
    assert_eq!((line.len(), code), (1, 0), "{line:?}");
    let bare = line[0]["images"][0]["data"].as_str().unwrap();
    let bytes = STANDARD.decode(bare).unwrap();

    let list = json!({ "steps": [{ "render": asked },
        { "edit": { "ops": [{ "op": "render.size", "width": 640 }], "preview": asked } }] });
    let list = list.to_string();
    for (mode, more, input, files) in [
        (
            "render",
            ["--args", &one, "--out", dir],
            "",
            &["render-1.jpg"][..],
        ),
        (
            "run",
            ["-", "--out", dir, "--allow-overwrite"],
            &list,
            &["render-2.jpg", "edit-1.jpg"],
        ),
    ] {
        let (lines, code) = run(mode, &more, input);
        assert_eq!((lines.len(), code), (files.len(), 0), "{lines:?}");
        for (line, name) in lines.iter().zip(files) {
            let file = scratch.0.canonicalize().unwrap().join(name);
            let there = std::path::absolute(scratch.0.join(name)).unwrap();
            assert_eq!(
                line["images"],
                json!([{ "mime_type": "image/jpeg", "path": there }])
            );
            // The edit changed the shape of the picture.
            let same = std::fs::read(file).unwrap() == bytes;
            assert_eq!(same, name.starts_with("render"), "{name}");
        }
    }
    let (lines, code) = run("render", &["--out", path], "");
    assert_eq!(
        (&lines[0]["errors"][0]["code"], code),
        (&json!("BAD_ARGS"), 2)
    );

    let call = |method: &str, params: Value| {
        let call = json!({ "jsonrpc": "2.0", "id": 7, "method": method, "params": params });
        format!("{call}\n")
    };
    let (api, _) = run("api", &[], &call("render", asked.clone()));
    assert_eq!(api[0]["result"]["images"][0]["data"], bare);
    let tool = json!({ "name": "mmd_render", "arguments": asked });
    let (mcp, _) = run("mcp", &[], &call("tools/call", tool));
    let content = &mcp[0]["result"]["content"];
    assert_eq!(
        content[1],
        json!({ "type": "image", "mimeType": "image/jpeg", "data": bare })
    );
    let said: Value = serde_json::from_str(content[0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(said["frames"], json!([0, 7]));
}
