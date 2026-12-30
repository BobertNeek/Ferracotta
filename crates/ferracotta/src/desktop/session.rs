//! One JSON request and one flushed response per line. No implicit writes.
use super::*;
use bevy_ferracotta::{
    editor::{self, PartLibrary, StudioTheme},
    open_blueprint, save_part,
};
use ferracotta_core::{crossover_and_mutate, edit, BreedingConfig};
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{BufRead, Read, Write};

const HISTORY: usize = 32;
const LIMIT: usize = edit::MAX_PROGRAM_BYTES + 65536;

/// The same files ship in the desktop archives and Cargo-installed CLI.
pub(super) fn export_skill(root: &std::path::Path) -> Result<PathBuf, String> {
    use std::fs;
    let dest = root.join("ferracotta-use");
    fs::create_dir_all(root).map_err(|e| format!("{}: {e}", root.display()))?;
    fs::create_dir(&dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    let agents = dest.join("agents");
    let result = (|| -> std::io::Result<()> {
        fs::create_dir(&agents)?;
        fs::File::create_new(dest.join("SKILL.md"))?
            .write_all(include_bytes!("../../skills/ferracotta-use/SKILL.md"))?;
        fs::File::create_new(agents.join("openai.yaml"))?
            .write_all(include_bytes!("../../skills/ferracotta-use/agents/openai.yaml"))
    })();
    if let Err(e) = result {
        let _ = fs::remove_dir_all(&dest);
        return Err(format!("{}: {e}", dest.display()));
    }
    Ok(dest)
}

pub(super) fn guide() -> Value {
    json!({"protocol":"JSON lines, one reply per request, EOF or quit ends the process",
        "max_line_bytes":LIMIT,"history":HISTORY,
        "commands":{
            "sculpt":"delta [x,y,z], index? (omit to lift body and adjust legs)","harmony":"","anatomy":"",
            "palettes":"","save_palette":"","recall_palette":"index",
            "inspect":"","parts":"query?","form":"form","open":"path (.png or .json)","starter":"name",
            "apply":"program (versioned edit object), dry_run?","undo":"","redo":"",
            "breed":"path (second parent card or JSON), seed (u64)",
            "pick":"pixel [x,y], view? (match the render)","diagnose":"pose?, expression?, time?, speed?","render":"path (.png), view? (see view_defaults)",
            "export":"path (.png, .json, .glb, .blend or .fpart), part_id? (.fpart only)",
            "keep":"part_id? (omit to store body in Parts)","sheet":"path (.png)","bundle":"path (new directory)","quit":""
        },
        "example":[{"cmd":"inspect"},{"cmd":"apply","program":{"version":1,"operations":[{"op":"vary","seed":42}]}},{"cmd":"render","path":"variation.png","view":{"yaw":35}},{"cmd":"quit"}]
    })
}

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Sculpt {
        delta: [f32; 3],
        index: Option<usize>,
    },
    Harmony {},
    Anatomy {},
    Palettes {},
    SavePalette {},
    RecallPalette {
        index: usize,
    },
    Inspect {},
    Parts {
        query: Option<String>,
    },
    Form {
        form: CreatureFormId,
    },
    Open {
        path: PathBuf,
    },
    Starter {
        name: String,
    },
    Apply {
        program: Value,
        #[serde(default)]
        dry_run: bool,
    },
    Undo {},
    Redo {},
    Breed {
        path: PathBuf,
        seed: u64,
    },
    Diagnose {
        pose: Option<AnimationActivity>,
        expression: Option<CreatureExpression>,
        time: Option<f32>,
        speed: Option<f32>,
    },
    Pick {
        pixel: [usize; 2],
        #[serde(default)]
        view: ViewOptions,
    },
    Render {
        path: PathBuf,
        #[serde(default)]
        view: ViewOptions,
    },
    Export {
        path: PathBuf,
        part_id: Option<u32>,
    },
    Keep {
        part_id: Option<u32>,
    },
    Sheet {
        path: PathBuf,
    },
    Bundle {
        path: PathBuf,
    },
    Quit {},
}

struct Document {
    family: CreatureBlueprint,
    form: CreatureFormId,
}

struct Session<'a> {
    current: Document,
    examples: editor::StudioSamples,
    undo: Vec<Document>,
    redo: Vec<Document>,
    lib: &'a PartLibrary,
    style: &'a StudioTheme,
}

fn load(path: &std::path::Path) -> Result<CreatureBlueprint, String> {
    if !matches!(parts::suffix(path).as_str(), "json" | "png") {
        return Err("Use a creature card or family JSON".into());
    }
    open_blueprint(path)
}

impl Session<'_> {
    fn commit(&mut self, mut family: CreatureBlueprint, form: CreatureFormId) -> Result<(), String> {
        if family.variants.is_none() {
            family.auto_generate_variants();
        }
        family.validate().map_err(|e| e.to_string())?;
        if self.current.family == family {
            self.current.form = form;
            return Ok(());
        }
        if self.undo.len() == HISTORY {
            self.undo.remove(0);
        }
        self.undo.push(std::mem::replace(&mut self.current, Document { family, form }));
        self.redo.clear();
        Ok(())
    }

    fn execute(&mut self, request: Request) -> Result<Value, String> {
        let Document { family, form } = &self.current;
        let subject = parts::active(family, *form);
        let mut result = json!({});
        match request {
            Request::Palettes {} => result["palettes"] = json!(self.lib.palettes()?),
            Request::SavePalette {} => self.lib.save_palette(&subject.coat)?,
            Request::Sculpt { .. } | Request::Harmony {} | Request::Anatomy {} | Request::RecallPalette { .. } => {
                let mut next = family.clone();
                let bp = edit::form_mut(&mut next, *form);
                match request {
                    Request::Sculpt { delta, index } => editor::sculpt_body(bp, index, delta)?,
                    Request::Anatomy {} => editor::anatomy(&mut bp.coat),
                    Request::Harmony {} | Request::RecallPalette { .. } => {
                        let colors = if let Request::RecallPalette { index } = request {
                            *self.lib.palettes()?.get(index).ok_or("Unknown palette")?
                        } else {
                            editor::harmonized(&bp.coat)
                        };
                        ferracotta_core::variation::set_colors(&mut bp.coat, colors, bp.design.style.locks);
                    }
                    _ => unreachable!(),
                }
                self.commit(next, *form)?;
            }
            Request::Inspect {} => result = parts::inspect(family, *form),
            Request::Parts { query } => result = parts::list(self.lib, query.as_deref().unwrap_or(""))?,
            Request::Form { form } => self.current.form = form,
            Request::Open { path } => self.commit(load(&path)?, CreatureFormId::AdultFemale)?,
            Request::Starter { name } => self.commit(parts::starter(&name)?, CreatureFormId::AdultFemale)?,
            Request::Apply { mut program, dry_run } => {
                if program.get("form").is_none() {
                    program.as_object_mut().ok_or("Expected program object")?.insert("form".into(), json!(form));
                }

                let edited = edit::apply(family, &serde_json::to_vec(&program).map_err(|e| e.to_string())?, |key| {
                    self.examples.resolve(key, self.lib)
                })
                .map_err(|e| e.message)?;
                result["aliases"] = json!(edited.aliases);
                result["dry_run"] = json!(dry_run);
                result["rig"] = parts::rig_summary(parts::active(&edited.blueprint, edited.form));
                if dry_run {
                    result["proposed"] = parts::inspect(&edited.blueprint, edited.form);
                } else {
                    self.commit(edited.blueprint, edited.form)?;
                }
            }
            Request::Undo {} => {
                let prev = self.undo.pop().ok_or("Nothing to undo")?;
                self.redo.push(std::mem::replace(&mut self.current, prev));
            }
            Request::Redo {} => {
                let next = self.redo.pop().ok_or("Nothing to redo")?;
                self.undo.push(std::mem::replace(&mut self.current, next));
            }
            Request::Breed { path, seed } => {
                let parent = load(&path)?;
                let child = crossover_and_mutate(subject, &parent, seed, BreedingConfig::default());
                self.commit(child, CreatureFormId::AdultFemale)?;
            }
            Request::Diagnose { pose, expression, time, speed } => {
                let v = ViewOptions::default();
                result["diagnostics"] = editor::diagnose_view(
                    subject,
                    &ViewOptions {
                        pose: pose.unwrap_or_default(),
                        expression: expression.unwrap_or_default(),
                        time: time.unwrap_or(v.time),
                        speed: speed.unwrap_or(v.speed),
                        ..v
                    },
                )?;
            }
            Request::Keep { part_id } => {
                result["stored_part"] = json!(self.lib.keep(&parts::selected(subject, part_id)?)?)
            }
            Request::Bundle { path } => {
                parts::bundle(family, *form, &path, self.style)?;
                result["output"] = json!(path);
            }
            Request::Export { path, part_id } => {
                parts::check_output_preflight(&path, false)?;
                let ext = parts::suffix(&path);
                if part_id.is_some() && ext != "fpart" {
                    return Err("Use part_id only with .fpart".into());
                }
                match ext.as_str() {
                    "fpart" => save_part(&parts::selected(subject, part_id)?, &path)?,
                    "png" | "json" => editor::save_blueprint_with_theme(family, &path, self.style)?,
                    "glb" | "blend" => editor::save_blueprint_with_theme(subject, &path, self.style)?,
                    _ => return Err("Choose .png, .json, .glb, .blend or .fpart".into()),
                }
                result["output"] = json!(path);
            }
            Request::Pick { pixel, view } => result["hit"] = editor::pick_view(subject, &view, pixel)?,
            Request::Render { path, view } => {
                png(&path)?;
                parts::write_new_atomic(&path, &editor::render_view(subject, &view, self.style)?)?;
                result["output"] = json!(path);
                result["view"] = json!(view);
            }
            Request::Sheet { path } => {
                png(&path)?;
                parts::write_new_atomic(&path, &editor::view_sheet_with_theme(subject, 384, self.style)?)?;
                result["output"] = json!(path);
            }
            Request::Quit {} => result["quit"] = json!(true),
        }
        Ok(result)
    }
}

fn png(path: &std::path::Path) -> Result<(), String> {
    if parts::suffix(path) != "png" {
        return Err("Choose a .png destination".into());
    }
    parts::check_output_preflight(path, false)
}

pub(super) fn run(
    family: CreatureBlueprint,
    form: CreatureFormId,
    lib: &PartLibrary,
    style: &StudioTheme,
    mut input: impl BufRead,
    mut output: impl Write,
) -> Result<(), String> {
    let mut session =
        Session { examples: samples(), current: Document { family, form }, undo: vec![], redo: vec![], lib, style };
    let mut line = vec![];
    loop {
        line.clear();
        if input.by_ref().take((LIMIT + 1) as u64).read_until(b'\n', &mut line).map_err(|e| e.to_string())? == 0 {
            break;
        }
        let request = if line.len() > LIMIT {
            if !line.ends_with(b"\n") {
                input.skip_until(b'\n').map_err(|e| e.to_string())?;
            }
            Err("Session request too large".to_owned())
        } else {
            serde_json::from_slice::<Request>(line.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&line))
                .map_err(|e| e.to_string())
        };
        let quit = matches!(request, Ok(Request::Quit {}));
        let mut reply = match request.and_then(|request| session.execute(request)) {
            Ok(mut value) => {
                value["ok"] = json!(true);
                value
            }
            Err(e) => json!({"ok":false,"error":e}),
        };
        reply["digest"] = json!(session.current.family.digest_hex());
        reply["form"] = json!(session.current.form);
        reply["undo"] = json!(session.undo.len());
        reply["redo"] = json!(session.redo.len());
        writeln!(output, "{reply}").and_then(|_| output.flush()).map_err(|e| e.to_string())?;
        if quit {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn send(input: &[u8]) -> Vec<Value> {
        let mut family = CreatureBlueprint::default();
        family.auto_generate_variants();
        let mut output = vec![];
        run(family, CreatureFormId::AdultFemale, &PartLibrary::new("."), &StudioTheme::default(), input, &mut output)
            .unwrap();
        String::from_utf8(output).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    #[test]
    fn pip_open_mouth_picks_the_lining_and_previewing_a_mood_keeps_the_card_unchanged() {
        let r = send(
            br#"{"cmd":"starter","name":"pip"}
{"cmd":"pick","view":{"focus":3,"yaw":0,"elevation":2,"zoom":1.7,"size":[360,360],"pose":"signaling","time":0.121},"pixel":[180,180]}
{"cmd":"diagnose","expression":"excited"}
{"cmd":"diagnose","expression":"tired"}
{"cmd":"diagnose"}
"#,
        );
        assert!(r.iter().all(|v| v["ok"] == true && v["digest"] == r[0]["digest"] && v["undo"] == r[0]["undo"]));
        let hit = &r[1]["hit"];
        assert_eq!(hit["id"], 3);
        assert!(hit["rgb"].as_array().unwrap().iter().all(|value| value.as_u64().unwrap() < 70), "{hit}");
        assert_eq!(r[2]["diagnostics"]["expression"], "excited");
        assert_ne!(r[2]["diagnostics"]["instances"], r[3]["diagnostics"]["instances"]);
        assert_eq!(r[4]["diagnostics"]["expression"], "calm");
    }

    #[test]
    fn recover_from_errors_and_keep_undo_and_dry_runs_atomic() {
        let r = send(
            br#"{"cmd":"form","form":"baby"}
{"cmd":"apply","program":{"version":1,"operations":[{"op":"rename","name":"Tiny"}]},"dry_run":true}
{"cmd":"apply","program":{"version":1,"operations":[{"op":"rename","name":"Tiny"}]}}
garbage
{"cmd":"apply","program":{"version":1,"expected_digest":"old","operations":[]}}
{"cmd":"apply","program":{"version":1,"operations":[{"op":"rename","name":"Wrong"},{"op":"remove","target":999}]}}
{"cmd":"inspect"}
{"cmd":"undo"}
{"cmd":"redo"}
{"cmd":"undo"}
{"cmd":"sculpt","index":1,"delta":[0,0.1,0]}
{"cmd":"redo"}
{"cmd":"quit"}
{"cmd":"inspect"}
"#,
        );
        assert_eq!(r.len(), 13);
        assert_eq!(r[1]["digest"], r[0]["digest"]);
        assert_eq!(r[1]["proposed"]["digest"], r[2]["digest"]);
        assert_ne!(r[2]["digest"], r[0]["digest"]);
        for bad in &r[3..6] {
            assert_eq!(bad["ok"], false);
            assert_eq!(bad["digest"], r[2]["digest"]);
        }
        assert_eq!(r[6]["name"], "Tiny");
        assert_eq!(r[6]["form"], "baby");
        assert_eq!(r[7]["digest"], r[0]["digest"]);
        assert_eq!(r[8]["digest"], r[2]["digest"]);
        assert_eq!(r[10]["ok"], true);
        assert_eq!(r[11]["ok"], false);
        assert_eq!(r[12]["quit"], true);
    }

    #[test]
    fn oversized_request_is_drained_through_newline() {
        let mut input = vec![b' '; LIMIT + 80];
        input.extend_from_slice(b"\n{\"cmd\":\"inspect\"}\n");
        let r = send(&input);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0]["ok"], false);
        assert_eq!(r[1]["ok"], true);
    }
}
