//! The object carved on its faces (see [`crate::view3d::draw_solid`]) drawn by the graphics card, with OpenGL: the program already
//! draws its whole window with it (eframe's `glow`), so nothing changes in how the program starts and any computer that shows the
//! window can try it. The same meshes as the picture drawn on the processor ([`crate::raster3d`]), with the same test of every point
//! (is it material, or has a face cut it away), only in a shader: the meshes go to the card once and a turn of the view only draws
//! them again, so the object turns smoothly at full quality.
//!
//! It is used only when the program says it draws with OpenGL ([`offer`]), the person has not turned it off (program options, or
//! `CREATOR_3D=cpu` in the environment) and nothing has gone wrong with it: a shader that does not compile, a buffer the card does
//! not take or an error of OpenGL turn it off for the rest of the run, and the picture is drawn on the processor again.
use crate::raster3d::{Cuts, solid_mesh};
use crate::view3d::{Projector, SolidView};
use egui_glow::glow::{self, HasContext as _};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};

/// Not offered (no OpenGL, or the tests), offered, gone wrong.
const OFF: u8 = 0;
const OFFERED: u8 = 1;
const BROKEN: u8 = 2;
static STATE: AtomicU8 = AtomicU8::new(OFF);
/// The choice of the person (program options).
static WANTED: AtomicBool = AtomicBool::new(true);

/// The program draws its window with OpenGL (`cc.gl.is_some()` of eframe): the object may be drawn by the graphics card. Not when
/// `CREATOR_3D=cpu` is in the environment.
pub fn offer(gl: bool) {
    let cpu = std::env::var("CREATOR_3D").is_ok_and(|v| v.eq_ignore_ascii_case("cpu"));
    if gl && !cpu {
        let _ = STATE.compare_exchange(OFF, OFFERED, Ordering::SeqCst, Ordering::SeqCst);
    }
}

/// The choice of the program options: draw with the graphics card when it can.
pub fn set_wanted(on: bool) {
    WANTED.store(on, Ordering::Relaxed);
}

/// Whether the object is drawn by the graphics card now.
pub fn active() -> bool {
    STATE.load(Ordering::Relaxed) == OFFERED && WANTED.load(Ordering::Relaxed)
}

/// Whether drawing with the graphics card was tried and went wrong (then the processor draws).
pub fn failed() -> bool {
    STATE.load(Ordering::Relaxed) == BROKEN
}

/// The context of the window, to draw it again (on the processor) when the card has gone wrong.
static CTX: Mutex<Option<egui::Context>> = Mutex::new(None);

fn give_up(why: &str) {
    log::warn!("3D view: drawing with the graphics card is off ({why}); the processor draws it");
    STATE.store(BROKEN, Ordering::SeqCst);
    if let Some(ctx) = CTX.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        ctx.request_repaint();
    }
}

/// One face for the shader: from the space of the picture into its own, its size, depth and deepest cut, and how deep it is cut at
/// the points of a grid (16 bits in red and green; 65535 is cut through).
struct FaceData {
    back: [f32; 9],
    t: [f32; 3],
    f: [f32; 4],
    carved: bool,
    grid: [usize; 2],
    depths: Vec<u8>,
}

/// What the card draws of one object, made on the processor once for it.
pub struct GpuSolid {
    key: u64,
    /// For every point: x, y, z (the space of the picture), r, g, b (0 to 255) and the part (-1 a side of the block, else the face).
    verts: Vec<f32>,
    indices: Vec<u32>,
    faces: Vec<FaceData>,
    /// Half the size of the object: the depths of the picture are taken over it.
    radius: f32,
}

/// The biggest picture of the depths of a face (old cards take 2048 points a side).
const MAX_GRID: usize = 2048;
/// The most points of the mesh of one face.
const MAX_CELLS: f64 = 1_500_000.0;

/// The meshes and depths of `solid` for the card (made again when `key` changes: the object, or the quality).
pub fn prepare(solid: &SolidView, detail: f64, key: u64) -> Arc<GpuSolid> {
    let faces = &solid.faces;
    // A point of the mesh every step of the carving (finer with a higher quality), but not more than the card should take.
    let step_of = |c: &dyn crate::view3d::Carved, size: [f64; 2]| (c.step() / detail.clamp(0.1, 4.0)).max((size[0] * size[1] / MAX_CELLS).sqrt());
    let mesh = solid_mesh(solid, &|g| faces[g].carved.map_or(1.0, |c| step_of(c, faces[g].size)), None);
    let mut verts = Vec::with_capacity(mesh.verts.len() * 7);
    let mut part_of = vec![-1.0f32; mesh.verts.len()];
    for (t, part) in &mesh.tris {
        for i in t {
            part_of[*i as usize] = part.map_or(-1.0, |g| g as f32);
        }
    }
    for (v, part) in mesh.verts.iter().zip(&part_of) {
        let (p, c) = (v.pos(), v.colour());
        verts.extend([p[0] as f32, p[1] as f32, p[2] as f32, c[0], c[1], c[2], *part]);
    }
    let indices = mesh.tris.iter().flat_map(|(t, _)| *t).collect();
    let cuts = Cuts::of(faces);
    let faces = faces
        .iter()
        .enumerate()
        .map(|(g, f)| {
            let m = &f.to_view.m;
            let mut data = FaceData {
                back: [m[0][0], m[0][1], m[0][2], m[1][0], m[1][1], m[1][2], m[2][0], m[2][1], m[2][2]].map(|v| v as f32),
                t: f.to_view.t.map(|v| v as f32),
                f: [f.size[0] as f32, f.size[1] as f32, f.depth as f32, cuts.deepest[g] as f32],
                carved: f.carved.is_some(),
                grid: [2, 2],
                depths: vec![0; 16],
            };
            if let Some(c) = f.carved {
                let step = step_of(c, f.size);
                let cols = ((f.size[0] / step).ceil() as usize + 1).clamp(2, MAX_GRID);
                let rows = ((f.size[1] / step).ceil() as usize + 1).clamp(2, MAX_GRID);
                let (sx, sy) = (f.size[0] / (cols - 1) as f64, f.size[1] / (rows - 1) as f64);
                let mut depths = vec![0u8; cols * rows * 4];
                for r in 0..rows {
                    for col in 0..cols {
                        let cut = c.depth_at(col as f64 * sx, r as f64 * sy);
                        let v = if cut >= f.depth - 0.01 { 65535 } else { ((cut / f.depth.max(1e-6)).clamp(0.0, 1.0) * 65534.0).round() as u32 };
                        let k = (r * cols + col) * 4;
                        depths[k] = (v >> 8) as u8;
                        depths[k + 1] = (v & 255) as u8;
                        depths[k + 3] = 255;
                    }
                }
                data.grid = [cols, rows];
                data.depths = depths;
            }
            data
        })
        .collect();
    let shown = &solid.faces[solid.shown];
    let radius = ((shown.size[0].powi(2) + shown.size[1].powi(2) + shown.depth.powi(2)).sqrt() * 0.5 + 1.0) as f32;
    Arc::new(GpuSolid { key, verts, indices, faces, radius })
}

/// The camera for the shader.
#[derive(Clone, Copy)]
struct View {
    right: [f32; 3],
    up: [f32; 3],
    eye: [f32; 3],
    target: [f32; 3],
    scale: f32,
    centre: [f32; 2],
    rect: [f32; 4],
}

/// Draw `solid` (made by [`prepare`]) into `rect` of `painter`, as `pj` looks at it.
pub fn paint(painter: &egui::Painter, rect: egui::Rect, pj: &Projector, solid: Arc<GpuSolid>) {
    let view = View { right: pj.right, up: pj.up, eye: pj.eye, target: pj.target, scale: pj.scale, centre: [pj.centre.x, pj.centre.y], rect: [rect.min.x, rect.min.y, rect.width(), rect.height()] };
    let callback = egui_glow::CallbackFn::new(move |info, painter| {
        if STATE.load(Ordering::Relaxed) != OFFERED {
            return;
        }
        let gl = painter.gl();
        let mut state = GL.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: the calls of OpenGL are made on the thread and in the context egui paints with, inside its paint callback.
        let ok = unsafe { draw(gl, &mut state, &info, painter.intermediate_fbo(), &solid, &view) };
        if let Err(why) = ok {
            give_up(&why);
        }
    });
    painter.add(egui::PaintCallback { rect, callback: Arc::new(callback) });
}

/// What is kept on the card between the frames.
#[derive(Default)]
struct GlState {
    programs: Vec<(usize, glow::Program)>,
    quad: Option<glow::Program>,
    vao: Option<glow::VertexArray>,
    vbo: Option<glow::Buffer>,
    ibo: Option<glow::Buffer>,
    quad_vbo: Option<glow::Buffer>,
    uploaded: Option<u64>,
    count: i32,
    textures: Vec<glow::Texture>,
    fbo: Option<(glow::Framebuffer, glow::Texture, glow::Renderbuffer, i32, i32)>,
}

static GL: Mutex<GlState> = Mutex::new(GlState { programs: vec![], quad: None, vao: None, vbo: None, ibo: None, quad_vbo: None, uploaded: None, count: 0, textures: vec![], fbo: None });

/// The beginning of a shader for the version of GLSL the card speaks.
fn prelude(version: egui_glow::ShaderVersion, fragment: bool) -> String {
    let mut s = version.version_declaration().to_string();
    s.push_str("#ifdef GL_ES\n#ifdef GL_FRAGMENT_PRECISION_HIGH\nprecision highp float;\n#else\nprecision mediump float;\n#endif\n#endif\n");
    if version.is_new_shader_interface() {
        if fragment {
            s.push_str("#define VARYING in\nout vec4 frag_colour;\n#define FRAG_COLOUR frag_colour\n#define TEX texture\n");
        } else {
            s.push_str("#define ATTRIBUTE in\n#define VARYING out\n");
        }
    } else if fragment {
        s.push_str("#define VARYING varying\n#define FRAG_COLOUR gl_FragColor\n#define TEX texture2D\n");
    } else {
        s.push_str("#define ATTRIBUTE attribute\n#define VARYING varying\n");
    }
    s
}

const VERTEX: &str = "
ATTRIBUTE vec3 a_p;
ATTRIBUTE vec3 a_c;
ATTRIBUTE float a_part;
VARYING vec3 v_p;
VARYING vec3 v_c;
VARYING float v_part;
uniform vec3 u_right;
uniform vec3 u_up;
uniform vec3 u_eye;
uniform vec3 u_target;
uniform float u_scale;
uniform vec2 u_centre;
uniform vec4 u_rect;
uniform float u_radius;
void main() {
    vec3 d = a_p - u_target;
    float x = u_centre.x + dot(u_right, d) * u_scale;
    float y = u_centre.y - dot(u_up, d) * u_scale;
    float z = clamp(-dot(u_eye, d) / u_radius, -1.0, 1.0) * 0.999;
    gl_Position = vec4((x - u_rect.x) / u_rect.z * 2.0 - 1.0, 1.0 - (y - u_rect.y) / u_rect.w * 2.0, z, 1.0);
    v_p = a_p;
    v_c = a_c / 255.0;
    v_part = a_part;
}
";

/// The fragment shader for `n` faces: a point of a triangle is drawn only when it is material (as `raster3d::material` says).
fn fragment(n: usize) -> String {
    let mut s = String::from("VARYING vec3 v_p;\nVARYING vec3 v_c;\nVARYING float v_part;\n");
    s.push_str("float dec(vec4 t) { return (floor(t.r * 255.0 + 0.5) * 256.0 + floor(t.g * 255.0 + 0.5)) / 65534.0; }\n");
    for i in 0..n {
        s.push_str(&format!(
            "uniform mat3 u_m{i};\nuniform vec3 u_t{i};\nuniform vec4 u_f{i};\nuniform vec3 u_g{i};\nuniform sampler2D u_d{i};
float cut{i}(vec2 q) {{
    vec2 n = u_g{i}.yz;
    vec2 g = clamp(q / u_f{i}.xy * (n - 1.0), vec2(0.0), n - 1.0);
    vec2 b = floor(g);
    vec2 f = g - b;
    vec2 b1 = min(b + 1.0, n - 1.0);
    float a = dec(TEX(u_d{i}, (b + 0.5) / n));
    float c = dec(TEX(u_d{i}, (vec2(b1.x, b.y) + 0.5) / n));
    float d = dec(TEX(u_d{i}, (vec2(b.x, b1.y) + 0.5) / n));
    float e = dec(TEX(u_d{i}, (b1 + 0.5) / n));
    float v = mix(mix(a, c, f.x), mix(d, e, f.x), f.y);
    return v >= 1.0 ? u_f{i}.z : v * u_f{i}.z;
}}
bool cut_by{i}(vec3 p) {{
    if (u_g{i}.x < 0.5) return false;
    vec3 q = u_m{i} * (p - u_t{i});
    float under = -q.z;
    if (under > u_f{i}.w + 0.02 || q.x < 0.0 || q.y < 0.0 || q.x > u_f{i}.x || q.y > u_f{i}.y) return false;
    float c = cut{i}(q.xy);
    return under < c - 0.002 || c >= u_f{i}.z - 0.01;
}}
bool through{i}(vec3 p) {{
    if (u_g{i}.x < 0.5) return false;
    vec3 q = u_m{i} * (p - u_t{i});
    return cut{i}(q.xy) >= u_f{i}.z - 0.01 && -q.z >= u_f{i}.z - 0.02;
}}
"
        ));
    }
    s.push_str("void main() {\n    float part = floor(v_part + 0.5);\n");
    for i in 0..n {
        s.push_str(&format!("    if (part != {i}.0 && cut_by{i}(v_p)) discard;\n    if (part == {i}.0 && through{i}(v_p)) discard;\n"));
    }
    s.push_str("    FRAG_COLOUR = vec4(v_c, 1.0);\n}\n");
    s
}

const QUAD_VERTEX: &str = "
ATTRIBUTE vec2 a_xy;
VARYING vec2 v_uv;
void main() {
    v_uv = a_xy * 0.5 + 0.5;
    gl_Position = vec4(a_xy, 0.0, 1.0);
}
";

const QUAD_FRAGMENT: &str = "
VARYING vec2 v_uv;
uniform sampler2D u_picture;
void main() {
    FRAG_COLOUR = TEX(u_picture, v_uv);
}
";

unsafe fn program(gl: &glow::Context, vertex: &str, fragment: &str, attributes: &[&str]) -> Result<glow::Program, String> {
    unsafe {
        let version = egui_glow::ShaderVersion::get(gl);
        let p = gl.create_program()?;
        let mut shaders = vec![];
        for (kind, src) in [(glow::VERTEX_SHADER, format!("{}{vertex}", prelude(version, false))), (glow::FRAGMENT_SHADER, format!("{}{fragment}", prelude(version, true)))] {
            let sh = gl.create_shader(kind)?;
            gl.shader_source(sh, &src);
            gl.compile_shader(sh);
            if !gl.get_shader_compile_status(sh) {
                return Err(format!("a shader does not compile: {}", gl.get_shader_info_log(sh)));
            }
            gl.attach_shader(p, sh);
            shaders.push(sh);
        }
        for (i, a) in attributes.iter().enumerate() {
            gl.bind_attrib_location(p, i as u32, a);
        }
        gl.link_program(p);
        if !gl.get_program_link_status(p) {
            return Err(format!("the shaders do not link: {}", gl.get_program_info_log(p)));
        }
        for sh in shaders {
            gl.detach_shader(p, sh);
            gl.delete_shader(sh);
        }
        Ok(p)
    }
}

fn has_vao(gl: &glow::Context) -> bool {
    let v = gl.version();
    v.major >= 3
}

/// Draw the object: into a picture of its own with a depth buffer (the window has none), then that picture onto the window.
unsafe fn draw(gl: &glow::Context, st: &mut GlState, info: &egui::PaintCallbackInfo, target: Option<glow::Framebuffer>, solid: &GpuSolid, view: &View) -> Result<(), String> {
    unsafe {
        let vp = info.viewport_in_pixels();
        let (w, h) = (vp.width_px.max(1), vp.height_px.max(1));
        let n = solid.faces.len();
        if st.vao.is_none() && has_vao(gl) {
            st.vao = Some(gl.create_vertex_array()?);
        }
        if let Some(vao) = st.vao {
            gl.bind_vertex_array(Some(vao));
        }
        let prog = match st.programs.iter().find(|(k, _)| *k == n) {
            Some((_, p)) => *p,
            None => {
                let p = program(gl, VERTEX, &fragment(n), &["a_p", "a_c", "a_part"])?;
                st.programs.push((n, p));
                p
            }
        };
        let quad = match st.quad {
            Some(q) => q,
            None => {
                let q = program(gl, QUAD_VERTEX, QUAD_FRAGMENT, &["a_xy"])?;
                st.quad = Some(q);
                q
            }
        };
        // The meshes and the depths of the faces go to the card once for an object.
        if st.uploaded != Some(solid.key) {
            let vbo = match st.vbo {
                Some(b) => b,
                None => *st.vbo.insert(gl.create_buffer()?),
            };
            let ibo = match st.ibo {
                Some(b) => b,
                None => *st.ibo.insert(gl.create_buffer()?),
            };
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes_f32(&solid.verts), glow::STATIC_DRAW);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ibo));
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, bytes_u32(&solid.indices), glow::STATIC_DRAW);
            for t in st.textures.drain(..) {
                gl.delete_texture(t);
            }
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            for f in &solid.faces {
                let t = gl.create_texture()?;
                gl.bind_texture(glow::TEXTURE_2D, Some(t));
                for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::NEAREST), (glow::TEXTURE_MAG_FILTER, glow::NEAREST), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
                }
                gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA as i32, f.grid[0] as i32, f.grid[1] as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&f.depths)));
                st.textures.push(t);
            }
            st.count = solid.indices.len() as i32;
            st.uploaded = Some(solid.key);
            let e = gl.get_error();
            if e != glow::NO_ERROR {
                st.uploaded = None;
                return Err(format!("the card did not take the meshes (error {e:#x})"));
            }
        }
        // The picture of its own, the size of the view.
        if st.fbo.is_none_or(|(_, _, _, fw, fh)| fw != w || fh != h) {
            if let Some((fb, tex, rb, _, _)) = st.fbo.take() {
                gl.delete_framebuffer(fb);
                gl.delete_texture(tex);
                gl.delete_renderbuffer(rb);
            }
            let tex = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::NEAREST), (glow::TEXTURE_MAG_FILTER, glow::NEAREST), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
            }
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
            let rb = gl.create_renderbuffer()?;
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(rb));
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH_COMPONENT16, w, h);
            let fb = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER, Some(rb));
            let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
            st.fbo = Some((fb, tex, rb, w, h));
            if status != glow::FRAMEBUFFER_COMPLETE {
                gl.bind_framebuffer(glow::FRAMEBUFFER, target);
                return Err(format!("no picture with a depth buffer (status {status:#x})"));
            }
        }
        let Some((fb, picture, _, _, _)) = st.fbo else { return Err("no picture".into()) };
        // The object into the picture.
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
        gl.viewport(0, 0, w, h);
        gl.disable(glow::SCISSOR_TEST);
        gl.disable(glow::BLEND);
        gl.disable(glow::CULL_FACE);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.depth_mask(true);
        gl.clear_depth_f32(1.0);
        gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        gl.enable(glow::DEPTH_TEST);
        gl.depth_func(glow::LESS);
        gl.use_program(Some(prog));
        let u = |name: &str| gl.get_uniform_location(prog, name);
        gl.uniform_3_f32(u("u_right").as_ref(), view.right[0], view.right[1], view.right[2]);
        gl.uniform_3_f32(u("u_up").as_ref(), view.up[0], view.up[1], view.up[2]);
        gl.uniform_3_f32(u("u_eye").as_ref(), view.eye[0], view.eye[1], view.eye[2]);
        gl.uniform_3_f32(u("u_target").as_ref(), view.target[0], view.target[1], view.target[2]);
        gl.uniform_1_f32(u("u_scale").as_ref(), view.scale);
        gl.uniform_2_f32(u("u_centre").as_ref(), view.centre[0], view.centre[1]);
        gl.uniform_4_f32(u("u_rect").as_ref(), view.rect[0], view.rect[1], view.rect[2], view.rect[3]);
        gl.uniform_1_f32(u("u_radius").as_ref(), solid.radius);
        for (i, f) in solid.faces.iter().enumerate() {
            gl.uniform_matrix_3_f32_slice(u(&format!("u_m{i}")).as_ref(), false, &f.back);
            gl.uniform_3_f32(u(&format!("u_t{i}")).as_ref(), f.t[0], f.t[1], f.t[2]);
            gl.uniform_4_f32(u(&format!("u_f{i}")).as_ref(), f.f[0], f.f[1], f.f[2], f.f[3]);
            gl.uniform_3_f32(u(&format!("u_g{i}")).as_ref(), if f.carved { 1.0 } else { 0.0 }, f.grid[0] as f32, f.grid[1] as f32);
            gl.active_texture(glow::TEXTURE0 + i as u32);
            gl.bind_texture(glow::TEXTURE_2D, st.textures.get(i).copied());
            gl.uniform_1_i32(u(&format!("u_d{i}")).as_ref(), i as i32);
        }
        gl.bind_buffer(glow::ARRAY_BUFFER, st.vbo);
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, st.ibo);
        let stride = 7 * 4;
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_f32(1, 3, glow::FLOAT, false, stride, 12);
        gl.enable_vertex_attrib_array(2);
        gl.vertex_attrib_pointer_f32(2, 1, glow::FLOAT, false, stride, 24);
        gl.draw_elements(glow::TRIANGLES, st.count, glow::UNSIGNED_INT, 0);
        gl.disable_vertex_attrib_array(2);
        gl.disable(glow::DEPTH_TEST);
        // The picture onto the window, where egui draws.
        gl.bind_framebuffer(glow::FRAMEBUFFER, target);
        gl.viewport(vp.left_px, vp.from_bottom_px, vp.width_px, vp.height_px);
        let clip = info.clip_rect_in_pixels();
        gl.enable(glow::SCISSOR_TEST);
        gl.scissor(clip.left_px, clip.from_bottom_px, clip.width_px, clip.height_px);
        gl.enable(glow::BLEND);
        gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        gl.use_program(Some(quad));
        let qb = match st.quad_vbo {
            Some(b) => b,
            None => {
                let b = gl.create_buffer()?;
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(b));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes_f32(&[-1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0]), glow::STATIC_DRAW);
                *st.quad_vbo.insert(b)
            }
        };
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(qb));
        gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);
        gl.disable_vertex_attrib_array(1);
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(picture));
        gl.uniform_1_i32(gl.get_uniform_location(quad, "u_picture").as_ref(), 0);
        gl.draw_arrays(glow::TRIANGLES, 0, 6);
        gl.disable_vertex_attrib_array(0);
        gl.bind_buffer(glow::ARRAY_BUFFER, None);
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, None);
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.use_program(None);
        if st.vao.is_some() {
            gl.bind_vertex_array(None);
        }
        let e = gl.get_error();
        if e != glow::NO_ERROR {
            return Err(format!("error {e:#x} of OpenGL"));
        }
        Ok(())
    }
}

fn bytes_f32(v: &[f32]) -> &[u8] {
    // SAFETY: f32 has no padding and any byte is a valid u8; the length is the size of the slice in bytes.
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), std::mem::size_of_val(v)) }
}

fn bytes_u32(v: &[u32]) -> &[u8] {
    // SAFETY: as `bytes_f32`.
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), std::mem::size_of_val(v)) }
}

/// The key of what the card keeps: the object as made and its quality.
pub fn key_of(solid_key: u64, quality: u8) -> u64 {
    solid_key.rotate_left(8) ^ quality as u64 ^ 0x9e37_79b9_7f4a_7c15
}

/// The object made for the card last, kept while it does not change (a turn of the view does not change it).
static MADE: Mutex<Option<Arc<GpuSolid>>> = Mutex::new(None);

/// Draw `solid` with the card when it is on ([`active`]): true when it was drawn so, false when the processor has to draw it.
pub fn try_draw(painter: &egui::Painter, rect: egui::Rect, pj: &Projector, solid: &SolidView, quality: u8) -> bool {
    if !active() {
        return false;
    }
    let key = key_of(solid.key, quality);
    let made = {
        let mut m = MADE.lock().unwrap_or_else(|e| e.into_inner());
        match m.as_ref().filter(|s| s.key == key) {
            Some(s) => s.clone(),
            None => {
                let s = prepare(solid, crate::view3d::quality_detail(quality), key);
                *m = Some(s.clone());
                s
            }
        }
    };
    CTX.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(|| painter.ctx().clone());
    paint(painter, rect, pj, made);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view3d::{Carved, FaceFrame, SolidFace};
    use base_core::faces::Solid;
    use std::cell::RefCell;

    struct Pocket;
    impl Carved for Pocket {
        fn depth_at(&self, x: f64, y: f64) -> f64 {
            if (x - 20.0).abs() < 5.0 && (y - 20.0).abs() < 5.0 { 4.0 } else { 0.0 }
        }
        fn step(&self) -> f64 {
            0.5
        }
        fn deepest(&self) -> f64 {
            4.0
        }
    }

    /// What goes to the card: seven numbers a point, triangles of points that are there, a picture of the depths of every carved
    /// face (four bytes a point), the pocket in it, and nothing for a face that is not carved.
    #[test]
    fn the_object_for_the_card_has_its_meshes_and_the_depths_of_its_faces() {
        let solid = Solid::block(40.0, 40.0, 20.0);
        let fr = FaceFrame::of(&solid, 0);
        let cache = RefCell::new(None);
        let faces = (0..solid.count())
            .map(|j| {
                let f = solid.face(j);
                SolidFace { carved: (j == 0).then_some(&Pocket as &dyn Carved), to_view: fr.moves[j], size: [f.w, f.h], depth: f.depth, letter: Solid::letter(j) }
            })
            .collect();
        let view = SolidView { faces, shown: 0, colour: [200, 160, 120], key: 3, cache: &cache };
        let g = prepare(&view, 1.0, 9);
        assert_eq!(g.verts.len() % 7, 0);
        let n = (g.verts.len() / 7) as u32;
        assert!(g.indices.len() >= 6 * 6 && g.indices.len() % 3 == 0 && g.indices.iter().all(|i| *i < n), "the sides and the pocket");
        assert_eq!(g.faces.len(), 6);
        let a = &g.faces[0];
        assert!(a.carved && a.depths.len() == a.grid[0] * a.grid[1] * 4);
        // The middle of the pocket: 4 of 20 mm deep.
        let (cols, rows) = (a.grid[0], a.grid[1]);
        let k = ((rows - 1) / 2 * cols + (cols - 1) / 2) * 4;
        let v = (a.depths[k] as f64 * 256.0 + a.depths[k + 1] as f64) / 65534.0 * 20.0;
        assert!((v - 4.0).abs() < 0.01, "{v}");
        assert!(g.faces[1..].iter().all(|f| !f.carved));
        // The shader is made for the number of faces.
        assert!(fragment(6).contains("cut_by5") && !fragment(6).contains("cut_by6"));
    }

    /// Without OpenGL offered (the tests, or `CREATOR_3D=cpu`) the processor draws.
    #[test]
    fn without_opengl_the_processor_draws() {
        assert!(!active() || STATE.load(Ordering::Relaxed) == OFFERED);
        let before = WANTED.load(Ordering::Relaxed);
        set_wanted(false);
        assert!(!active());
        set_wanted(before);
    }
}
