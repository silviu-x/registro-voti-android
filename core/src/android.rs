use crate::ui::{App, Node};
use egui::{
    pos2, vec2, Context, Event, ImeEvent, Key, Modifiers, PointerButton, RawInput, Rect,
    TouchPhase, ViewportId,
};
use egui_glow::{glow, Painter};
use jni::{
    errors::{Error, ThrowRuntimeExAndDefault},
    objects::{JObject, JString},
    sys::jboolean,
    EnvUnowned,
};
use libloading::Library;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

// App state follows the Android ViewModel. GPU resources belong to the current EGL thread.
static APPS: LazyLock<Mutex<HashMap<i64, App>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
thread_local! { static GL: RefCell<Option<Renderer>> = const { RefCell::new(None) }; }

struct Renderer {
    ctx: Context,
    painter: Painter,
    _gles: Library,
    nodes: Vec<Node>,
    note: Option<(String, usize, usize)>,
    note_revision: u64,
    size: [u32; 2],
}

impl Renderer {
    fn new(es: i32) -> Self {
        // GLSurfaceView calls us on its renderer thread with a current OpenGL ES context.
        let gles = unsafe {
            Library::new(if es >= 3 {
                "libGLESv3.so"
            } else {
                "libGLESv2.so"
            })
        }
        .unwrap();
        let gl = unsafe {
            glow::Context::from_loader_function(|name| {
                gles.get::<*const std::ffi::c_void>(name.as_bytes())
                    .map(|p| *p)
                    .unwrap_or(std::ptr::null())
            })
        };
        let painter = Painter::new(Arc::new(gl), "", None, false).unwrap();
        let ctx = Context::default();
        if let Ok(bytes) = std::fs::read("/system/fonts/Roboto-Regular.ttf") {
            crate::ui::set_system_font(bytes.clone());
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "android".into(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .insert(0, "android".into());
            ctx.set_fonts(fonts);
        }
        Self {
            ctx,
            painter,
            _gles: gles,
            nodes: Vec::new(),
            note: None,
            note_revision: 0,
            size: [0, 0],
        }
    }

    fn frame(
        &mut self,
        app: &mut App,
        size: [u32; 2],
        [density, scale, top_inset]: [f32; 3],
        time: f64,
        animate_pages: bool,
        events: Vec<Value>,
    ) -> String {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(size[0] as f32, size[1] as f32) / density,
            )),
            time: Some(time),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(density);
        for event in events {
            let text = event["text"].as_str().unwrap_or_default();
            let kind = event["event"].as_str().unwrap_or_default();
            match kind {
                "down" | "move" | "up" | "cancel" => {
                    if kind == "down" || kind == "cancel" {
                        app.cancel_fling();
                    }
                    if kind == "up" {
                        app.release_velocity(
                            event["velocityY"].as_f64().unwrap_or_default() as f32 / density,
                        );
                    }
                    let x = event["x"].as_f64().unwrap_or_default() as f32 / density;
                    let y = event["y"].as_f64().unwrap_or_default() as f32 / density;
                    let pos = pos2(x, y);
                    let phase = match kind {
                        "down" => TouchPhase::Start,
                        "move" => TouchPhase::Move,
                        "up" => TouchPhase::End,
                        _ => TouchPhase::Cancel,
                    };
                    input.events.push(Event::Touch {
                        device_id: egui::TouchDeviceId(0),
                        id: egui::TouchId(0),
                        phase,
                        pos,
                        force: None,
                    });
                    input.events.push(Event::PointerMoved(pos));
                    if kind != "move" {
                        input.events.push(Event::PointerButton {
                            pos: if kind == "cancel" {
                                pos2(-1.0, -1.0)
                            } else {
                                pos
                            },
                            button: PointerButton::Primary,
                            pressed: kind == "down",
                            modifiers: Modifiers::NONE,
                        });
                        if kind != "down" {
                            input.events.push(Event::PointerGone);
                        }
                    }
                }
                "scroll" => {
                    // TalkBack scroll actions have no pointer for egui to locate the viewport.
                    input.events.push(Event::PointerMoved(pos2(
                        size[0] as f32 * 0.5 / density,
                        size[1] as f32 * if app.popup_visible() { 0.5 } else { 0.3 } / density,
                    )));
                    input.events.push(Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: vec2(
                            0.,
                            event["dy"].as_f64().unwrap_or_default() as f32 / density,
                        ),
                        modifiers: Modifiers::NONE,
                    });
                }
                "noteEdit" => {
                    app.edit_note(&self.ctx, &event);
                    self.note_revision = event["revision"].as_u64().unwrap_or_default();
                }
                "text" => input.events.push(Event::Text(text.into())),
                "preedit" => input
                    .events
                    .push(Event::Ime(ImeEvent::Preedit(text.into()))),
                "compose" => input.events.push(Event::Ime(ImeEvent::Enabled)),
                "commit" => input.events.push(Event::Ime(ImeEvent::Commit(text.into()))),
                "end" => input.events.push(Event::Ime(ImeEvent::Disabled)),
                "paste" => input.events.push(Event::Paste(text.into())),
                "key" => {
                    if let Some(key) = Key::from_name(text) {
                        for pressed in [true, false] {
                            input.events.push(Event::Key {
                                key,
                                physical_key: None,
                                pressed,
                                repeat: false,
                                modifiers: if event["ctrl"] == true {
                                    Modifiers::COMMAND
                                } else {
                                    Modifiers::NONE
                                },
                            });
                        }
                    }
                }
                "blur" => self.ctx.memory_mut(|m| {
                    if let Some(id) = m.focused() {
                        m.surrender_focus(id);
                    }
                }),
                _ => app.event(event),
            }
        }
        let mut frame = Default::default();
        let out = self.ctx.run(input, |ctx| {
            frame = app.draw(
                ctx,
                scale,
                self.size != size,
                animate_pages,
                top_inset / density,
            )
        });
        self.size = size;
        let shapes = self.ctx.tessellate(out.shapes, out.pixels_per_point);
        self.painter.clear(size, [0.05, 0.08, 0.13, 1.0]);
        self.painter.paint_and_update_textures(
            size,
            out.pixels_per_point,
            &shapes,
            &out.textures_delta,
        );
        let delay = out.viewport_output[&ViewportId::ROOT]
            .repaint_delay
            .as_millis()
            .min(60_000) as u32;
        let mut result =
            json!({"delay":delay, "commands":std::mem::take(&mut app.commands), "ime":frame.ime});
        if frame.note != self.note {
            self.note = frame.note;
            result["note"] = json!(self.note);
            result["revision"] = json!(self.note_revision);
        }
        if frame.nodes != self.nodes {
            self.nodes = frame.nodes;
            result["nodes"] = json!(self.nodes);
        }
        result.to_string()
    }
}

#[no_mangle]
pub extern "system" fn Java_it_registrovoti_mobile_Rust_surface(
    mut unowned: EnvUnowned,
    _object: JObject,
    es: i32,
) {
    unowned
        .with_env(|_| -> std::result::Result<(), Error> {
            GL.with_borrow_mut(|current| {
                if es == 0 {
                    if let Some(mut gl) = current.take() {
                        gl.painter.destroy();
                    }
                } else {
                    *current = Some(Renderer::new(es));
                }
            });
            Ok(())
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

#[no_mangle]
pub extern "system" fn Java_it_registrovoti_mobile_Rust_frame<'local>(
    mut unowned: EnvUnowned<'local>,
    _object: JObject<'local>,
    session: i64,
    width: i32,
    height: i32,
    density: f32,
    scale: f32,
    top_inset: i32,
    time: f64,
    animate_pages: jboolean,
    events: JString<'local>,
) -> JString<'local> {
    unowned
        .with_env(|env| -> std::result::Result<_, Error> {
            let events = serde_json::from_str(&events.try_to_string(env)?).unwrap_or_default();
            let result = GL.with_borrow_mut(|current| {
                let mut apps = APPS.lock().unwrap_or_else(|e| e.into_inner());
                let app = apps.entry(session).or_default();
                current.as_mut().unwrap().frame(
                    app,
                    [width as u32, height as u32],
                    [density, scale, top_inset as f32],
                    time,
                    animate_pages,
                    events,
                )
            });
            env.new_string(result)
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

#[no_mangle]
pub extern "system" fn Java_it_registrovoti_mobile_Rust_release(
    mut unowned: EnvUnowned,
    _object: JObject,
    session: i64,
) {
    unowned
        .with_env(|_| -> std::result::Result<(), Error> {
            APPS.lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&session);
            Ok(())
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}
