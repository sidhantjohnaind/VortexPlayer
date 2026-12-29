use egui_glow::glow;
use egui_glow::glow::HasContext;

pub struct VideoSurface {
    pub fbo: Option<glow::Framebuffer>,
    pub texture: Option<glow::Texture>,
    pub width: i32,
    pub height: i32,
    pub has_rendered_any_frame: bool,
    blit_program: Option<glow::Program>,
    blit_vao: Option<glow::VertexArray>,
    blit_compile_failed: bool,
    last_frame_instant: Option<std::time::Instant>,
    last_file_path: String,
    jitter_ema_ms: f64,
    present_fps_ema: f64,
    present_drops: i64,
}

impl Default for VideoSurface {
    fn default() -> Self {
        Self::new()
    }
}

impl VideoSurface {
    pub fn new() -> Self {
        Self {
            fbo: None,
            texture: None,
            width: 0,
            height: 0,
            has_rendered_any_frame: false,
            blit_program: None,
            blit_vao: None,
            blit_compile_failed: false,
            last_frame_instant: None,
            last_file_path: String::new(),
            jitter_ema_ms: 0.0,
            present_fps_ema: 0.0,
            present_drops: 0,
        }
    }

    pub fn destroy(&mut self, gl: &glow::Context) {
        unsafe {
            if let Some(fbo) = self.fbo.take() {
                gl.delete_framebuffer(fbo);
            }
            if let Some(tex) = self.texture.take() {
                gl.delete_texture(tex);
            }
        }
        self.width = 0;
        self.height = 0;
        self.has_rendered_any_frame = false;
    }

    pub fn destroy_all(&mut self, gl: &glow::Context) {
        self.destroy(gl);
        unsafe {
            if let Some(prog) = self.blit_program.take() {
                gl.delete_program(prog);
            }
            if let Some(vao) = self.blit_vao.take() {
                gl.delete_vertex_array(vao);
            }
        }
        self.blit_compile_failed = false;
    }

    pub fn ensure_surface(&mut self, gl: &glow::Context, w: i32, h: i32) -> Result<i32, String> {
        if w <= 0 || h <= 0 {
            return Err("Invalid surface dimensions".to_string());
        }
        if self.fbo.is_some() && self.width == w && self.height == h {
            if let Some(fbo) = self.fbo {
                return Ok(Self::fbo_to_i32(fbo));
            }
        }

        self.destroy(gl);

        unsafe {
            let tex = gl.create_texture().map_err(|e| format!("glCreateTexture failed: {}", e))?;
            let fbo = match gl.create_framebuffer() {
                Ok(f) => f,
                Err(e) => {
                    gl.delete_texture(tex);
                    return Err(format!("glCreateFramebuffer failed: {}", e));
                }
            };

            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA as i32,
                w,
                h,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(None),
            );
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(tex),
                0,
            );

            let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.bind_texture(glow::TEXTURE_2D, None);

            if status != glow::FRAMEBUFFER_COMPLETE {
                gl.delete_framebuffer(fbo);
                gl.delete_texture(tex);
                return Err(format!("Framebuffer incomplete: status 0x{:X}", status));
            }

            let raw_id = Self::fbo_to_i32(fbo);
            self.fbo = Some(fbo);
            self.texture = Some(tex);
            self.width = w;
            self.height = h;
            Ok(raw_id)
        }
    }

    #[inline]
    pub fn fbo_to_i32(fbo: glow::Framebuffer) -> i32 {
        fbo.0.get() as i32
    }

    fn ensure_blit_pipeline(&mut self, gl: &glow::Context) {
        if (self.blit_program.is_some() && self.blit_vao.is_some()) || self.blit_compile_failed {
            return;
        }
        unsafe {
            // Try desktop OpenGL 3.2 (#version 150) first, then OpenGL ES 3.0 (#version 300 es)
            // for ARM SBCs / Wayland-EGL ES drivers / embedded GPUs.
            let variants: [(&str, &str); 2] = [
                (
                    "#version 150\nout vec2 v_uv;\nvoid main() {\n    vec2 pos = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);\n    v_uv = pos * 0.5 + 0.5;\n    gl_Position = vec4(pos, 0.0, 1.0);\n}\n",
                    "#version 150\nin vec2 v_uv;\nuniform sampler2D u_tex;\nout vec4 o_color;\nvoid main() {\n    o_color = vec4(texture(u_tex, v_uv).rgb, 1.0);\n}\n",
                ),
                (
                    "#version 300 es\nout vec2 v_uv;\nvoid main() {\n    vec2 pos = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);\n    v_uv = pos * 0.5 + 0.5;\n    gl_Position = vec4(pos, 0.0, 1.0);\n}\n",
                    "#version 300 es\nprecision mediump float;\nin vec2 v_uv;\nuniform sampler2D u_tex;\nout vec4 o_color;\nvoid main() {\n    o_color = vec4(texture(u_tex, v_uv).rgb, 1.0);\n}\n",
                ),
            ];
            let mut linked_program = None;
            for (vert_src, frag_src) in variants {
                let Ok(program) = gl.create_program() else { return };
                let Ok(vs) = gl.create_shader(glow::VERTEX_SHADER) else {
                    gl.delete_program(program);
                    return;
                };
                let Ok(fs) = gl.create_shader(glow::FRAGMENT_SHADER) else {
                    gl.delete_shader(vs);
                    gl.delete_program(program);
                    return;
                };
                gl.shader_source(vs, vert_src);
                gl.compile_shader(vs);
                gl.shader_source(fs, frag_src);
                gl.compile_shader(fs);
                if !gl.get_shader_compile_status(vs) || !gl.get_shader_compile_status(fs) {
                    gl.delete_shader(vs);
                    gl.delete_shader(fs);
                    gl.delete_program(program);
                    continue;
                }
                gl.attach_shader(program, vs);
                gl.attach_shader(program, fs);
                gl.link_program(program);
                gl.delete_shader(vs);
                gl.delete_shader(fs);
                if gl.get_program_link_status(program) {
                    linked_program = Some(program);
                    break;
                }
                gl.delete_program(program);
            }
            let Some(program) = linked_program else {
                self.blit_compile_failed = true;
                return;
            };
            let Ok(vao) = gl.create_vertex_array() else {
                gl.delete_program(program);
                return;
            };
            self.blit_program = Some(program);
            self.blit_vao = Some(vao);
        }
    }

    /// Copy the rendered frame to the screen at the given destination.
    pub fn blit_to_screen(&mut self, gl: &glow::Context, dst_x: i32, dst_y: i32, dst_w: i32, dst_h: i32) {
        self.ensure_blit_pipeline(gl);
        if let (Some(tex), Some(program), Some(vao)) = (self.texture, self.blit_program, self.blit_vao) {
            unsafe {
                let mut prev_vp = [0i32; 4];
                gl.get_parameter_i32_slice(glow::VIEWPORT, &mut prev_vp);
                let scissor_was = gl.is_enabled(glow::SCISSOR_TEST);
                let blend_was = gl.is_enabled(glow::BLEND);
                let depth_was = gl.is_enabled(glow::DEPTH_TEST);
                let cull_was = gl.is_enabled(glow::CULL_FACE);

                if scissor_was { gl.disable(glow::SCISSOR_TEST); }
                if blend_was { gl.disable(glow::BLEND); }
                if depth_was { gl.disable(glow::DEPTH_TEST); }
                if cull_was { gl.disable(glow::CULL_FACE); }

                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, None);
                gl.viewport(dst_x, dst_y, dst_w, dst_h);
                gl.use_program(Some(program));
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(tex));
                if let Some(loc) = gl.get_uniform_location(program, "u_tex") {
                    gl.uniform_1_i32(Some(&loc), 0);
                }
                gl.bind_vertex_array(Some(vao));
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                gl.bind_vertex_array(None);
                gl.bind_texture(glow::TEXTURE_2D, None);
                gl.use_program(None);

                gl.viewport(prev_vp[0], prev_vp[1], prev_vp[2], prev_vp[3]);
                if scissor_was { gl.enable(glow::SCISSOR_TEST); }
                if blend_was { gl.enable(glow::BLEND); }
                if depth_was { gl.enable(glow::DEPTH_TEST); }
                if cull_was { gl.enable(glow::CULL_FACE); }
                return;
            }
        }

        if let Some(fbo) = self.fbo {
            unsafe {
                let scissor_was_enabled = gl.is_enabled(glow::SCISSOR_TEST);
                if scissor_was_enabled {
                    gl.disable(glow::SCISSOR_TEST);
                }
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fbo));
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, None);
                gl.blit_framebuffer(
                    0,
                    0,
                    self.width,
                    self.height,
                    dst_x,
                    dst_y,
                    dst_x + dst_w,
                    dst_y + dst_h,
                    glow::COLOR_BUFFER_BIT,
                    glow::NEAREST,
                );
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, None);
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, None);
                if scissor_was_enabled {
                    gl.enable(glow::SCISSOR_TEST);
                }
            }
        }
    }

    pub fn render_video(&mut self, gl: &glow::Context, player: &crate::engine::Player, w: i32, h: i32, dst_x: i32, dst_y: i32) {
        if w <= 0 || h <= 0 {
            return;
        }
        let size_changed = self.width != w || self.height != h;
        let had_rendered = self.has_rendered_any_frame;
        let force = size_changed;
        if let Err(err) = self.ensure_surface(gl, w, h) {
            static LOGGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !LOGGED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                eprintln!("⚠️ VideoSurface ensure_surface failed: {}", err);
            }
        }
        let fbo_id = match self.fbo {
            Some(fbo) => Self::fbo_to_i32(fbo),
            None => {
                // No offscreen target available: let mpv draw straight to the
                // screen instead of showing nothing at all.
                unsafe {
                    gl.viewport(dst_x, dst_y, w, h);
                    gl.disable(glow::SCISSOR_TEST);
                    gl.disable(glow::BLEND);
                }
                if player.render_to_surface(0, w, h, true) {
                    self.has_rendered_any_frame = true;
                }
                return;
            }
        };
        if size_changed {
            // Fresh FBO: start from black so no stale content shows through.
            // This must only happen on (re)creation - clearing on every frame
            // would wipe the picture whenever mpv has no freshly decoded frame.
            unsafe {
                gl.bind_framebuffer(glow::FRAMEBUFFER, self.fbo);
                gl.clear_color(0.0, 0.0, 0.0, 1.0);
                gl.clear(glow::COLOR_BUFFER_BIT);
                gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            }
            // Preserve the "has rendered" flag across FBO recreation so a
            // forced re-render after a resize actually blits the new frame.
            self.has_rendered_any_frame = had_rendered;
        }
        let mut file_changed = false;
        let got_frame = player.render_to_surface(fbo_id, w, h, force);
        if got_frame {
            let (is_paused, is_seeking, video_fps, file_path) = if let Ok(st) = player.stats.try_lock() {
                (st.is_paused, st.is_seeking, st.video_fps, st.file_path.clone())
            } else {
                (false, false, 0.0, String::new())
            };
            if !file_path.is_empty() && file_path != self.last_file_path {
                self.last_file_path = file_path;
                self.has_rendered_any_frame = false;
                self.last_frame_instant = None;
                self.jitter_ema_ms = 0.0;
                self.present_fps_ema = 0.0;
                self.present_drops = 0;
                file_changed = true;
            }
            let now = std::time::Instant::now();
            if is_paused || is_seeking {
                self.last_frame_instant = None;
            } else {
                if let Some(prev) = self.last_frame_instant {
                    let dt_ms = now.duration_since(prev).as_secs_f64() * 1000.0;
                    if dt_ms > 1.0 && dt_ms < 500.0 {
                        let safe_fps = if video_fps.is_finite() && video_fps > 1.0 { video_fps } else { 24.0 };
                        let target_ms = 1000.0 / safe_fps;
                        let jitter = (dt_ms - target_ms).abs();
                        self.jitter_ema_ms = if self.jitter_ema_ms == 0.0 {
                            jitter
                        } else {
                            self.jitter_ema_ms * 0.85 + jitter * 0.15
                        };
                        let inst_fps = (1000.0 / dt_ms).min(if video_fps.is_finite() && video_fps > 1.0 { video_fps * 1.15 } else { 120.0 });
                        self.present_fps_ema = if self.present_fps_ema == 0.0 {
                            inst_fps
                        } else {
                            self.present_fps_ema * 0.96 + inst_fps * 0.04
                        };
                        if dt_ms > target_ms * 2.2 {
                            let missed = ((dt_ms / target_ms).floor().min(1000.0) as i64 - 1).max(1);
                            self.present_drops = self.present_drops.saturating_add(missed);
                        }
                        player.update_presentation_metrics(
                            self.jitter_ema_ms,
                            self.present_drops,
                            self.present_fps_ema,
                        );
                    }
                }
                self.last_frame_instant = Some(now);
            }
        }
        if got_frame || (force && had_rendered && !file_changed) {
            self.has_rendered_any_frame = true;
        }
        if self.has_rendered_any_frame {
            self.blit_to_screen(gl, dst_x, dst_y, w, h);
        }
    }
}
