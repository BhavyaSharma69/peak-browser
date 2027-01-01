//! Draws the scenes from look.rs with Direct2D and DirectWrite, into a bitmap
//! that is then copied to a window or used as a see-through one.

use crate::look::{self, Rgba, Scene, Shape, Step};
use crate::theme::{self, Theme};
use std::collections::HashMap;
use windows::core::{w, Result, HSTRING};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_numerics::Vector2;

pub type Icons = HashMap<String, Option<ID2D1Bitmap>>;

pub struct Painter {
    d2d: ID2D1Factory,
    dw: IDWriteFactory,
    wic: IWICImagingFactory,
    target: ID2D1DCRenderTarget,
}

/// A bitmap in memory, in real pixels.
pub struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    pub w: i32,
    pub h: i32,
}

impl Surface {
    pub fn new(w: i32, h: i32) -> Surface {
        let (w, h) = (w.max(1), h.max(1));
        unsafe {
            let dc = CreateCompatibleDC(None);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // the first line is at the top
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).unwrap_or_default();
            let old = SelectObject(dc, bitmap.into());
            Surface { dc, bitmap, old, w, h }
        }
    }
    pub fn copy_to(&self, to: HDC, x: i32, y: i32) {
        unsafe {
            let _ = BitBlt(to, x, y, self.w, self.h, Some(self.dc), 0, 0, SRCCOPY);
        }
    }
    /// Puts the picture on a layered window, with its see-through parts.
    pub fn show_on(&self, window: HWND, x: i32, y: i32, alpha: f64) {
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: (alpha.clamp(0.0, 1.0) * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
        unsafe {
            let _ = UpdateLayeredWindow(
                window, None, Some(&POINT { x, y }), Some(&SIZE { cx: self.w, cy: self.h }), Some(self.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA,
            );
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// The theme's font on Windows: regular family, bold family.
pub fn family(bold: bool) -> &'static str {
    match theme::now() {
        Theme::Standard | Theme::Basic => "Segoe UI",
        Theme::Antique => "Palatino Linotype",
        Theme::Brainfuck | Theme::Blueprint => "Consolas",
        Theme::Chill => "Segoe UI",
        Theme::Cool if bold => "Arial Black",
        Theme::Cool | Theme::Cockpit => "Bahnschrift",
        Theme::Blackboard => "Segoe Print",
    }
}

pub fn font_size(size: f64) -> f64 {
    size * match theme::now() {
        Theme::Brainfuck | Theme::Blueprint => 1.02,
        Theme::Blackboard => 0.9,
        Theme::Cockpit => 1.04,
        _ => 1.0,
    }
}

fn paint_color(c: Rgba) -> D2D1_COLOR_F {
    let part = |shift: u32| ((c.0 >> shift) & 255) as f32 / 255.0;
    D2D1_COLOR_F { r: part(16), g: part(8), b: part(0), a: c.1 as f32 }
}

fn area(b: &look::Box2) -> D2D_RECT_F {
    D2D_RECT_F { left: b.x as f32, top: b.y as f32, right: (b.x + b.w) as f32, bottom: (b.y + b.h) as f32 }
}

impl Painter {
    pub fn new() -> Result<Painter> {
        unsafe {
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            // Small areas, so the processor is fast enough and nothing is lost when
            // the graphics driver restarts.
            let target = d2d.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                ..Default::default()
            })?;
            Ok(Painter { d2d, dw, wic, target })
        }
    }

    /// A site's icon from its file.
    pub fn picture(&self, bytes: &[u8]) -> Option<ID2D1Bitmap> {
        unsafe {
            let stream = self.wic.CreateStream().ok()?;
            stream.InitializeFromMemory(bytes).ok()?;
            let decoder = self.wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
            let frame = decoder.GetFrame(0).ok()?;
            let even = self.wic.CreateFormatConverter().ok()?;
            even.Initialize(&frame, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom).ok()?;
            // The bitmap belongs to this target, and may be used on any surface.
            self.target.CreateBitmapFromWicBitmap(&even, None).ok()
        }
    }

    pub fn draw(&self, on: &Surface, scene: &Scene, scale: f64, icons: &Icons) {
        unsafe {
            let t = &self.target;
            let all = RECT { left: 0, top: 0, right: on.w, bottom: on.h };
            if t.BindDC(on.dc, &all).is_err() {
                return;
            }
            let dpi = (96.0 * scale) as f32;
            t.SetDpi(dpi, dpi);
            t.BeginDraw();
            t.Clear(Some(&D2D1_COLOR_F::default()));
            t.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            for s in &scene.shapes {
                let _ = self.shape(s, icons);
            }
            let _ = t.EndDraw(None, None);
        }
    }

    unsafe fn shape(&self, shape: &Shape, icons: &Icons) -> Result<()> {
        let t = &self.target;
        let brush = |c: Rgba| t.CreateSolidColorBrush(&paint_color(c), None);
        let rounded = |b: &look::Box2, r: f64| {
            let r = theme::now().round(r).min(b.w / 2.0).min(b.h / 2.0).max(0.0) as f32;
            D2D1_ROUNDED_RECT { rect: area(b), radiusX: r, radiusY: r }
        };
        match shape {
            Shape::Fill { at, r, color } => {
                if theme::now().round(*r) < 0.5 {
                    t.FillRectangle(&area(at), &brush(*color)?);
                } else {
                    t.FillRoundedRectangle(&rounded(at, *r), &brush(*color)?);
                }
            }
            Shape::Line { at, r, color } => {
                let inside = look::bx(at.x + 0.5, at.y + 0.5, at.w - 1.0, at.h - 1.0);
                t.DrawRoundedRectangle(&rounded(&inside, (r - 0.5).max(0.0)), &brush(*color)?, 1.0, None);
            }
            Shape::Text { at, text, size, bold, center, color } => {
                let align = if *center { DWRITE_TEXT_ALIGNMENT_CENTER } else { DWRITE_TEXT_ALIGNMENT_LEADING };
                self.text(at, text, *size, *bold, align, *color)?;
            }
            Shape::Right { at, text, size, color } => self.text(at, text, *size, false, DWRITE_TEXT_ALIGNMENT_TRAILING, *color)?,
            Shape::Icon { at, path, solid, color } => {
                let g = self.d2d.CreatePathGeometry()?;
                let sink = g.Open()?;
                let p = |x: f64, y: f64| Vector2 { X: x as f32, Y: y as f32 };
                let begin = if *solid { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW };
                let mut open = false;
                for step in look::steps(path, *at) {
                    match step {
                        Step::Move(x, y) => {
                            if open {
                                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                            }
                            sink.BeginFigure(p(x, y), begin);
                            open = true;
                        }
                        Step::Line(x, y) => sink.AddLine(p(x, y)),
                        Step::Curve([a, b, c, d, x, y]) => sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(a, b), point2: p(c, d), point3: p(x, y) }),
                        Step::Close => {
                            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                            open = false;
                        }
                    }
                }
                if open {
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                }
                sink.Close()?;
                if *solid {
                    t.FillGeometry(&g, &brush(*color)?, None);
                } else {
                    let round = D2D1_STROKE_STYLE_PROPERTIES {
                        startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 1.0,
                        ..Default::default()
                    };
                    let style = self.d2d.CreateStrokeStyle(&round, None)?;
                    t.DrawGeometry(&g, &brush(*color)?, 1.5, &style);
                }
            }
            Shape::Site { at, site, mark } => match icons.get(site) {
                Some(Some(b)) => t.DrawBitmap(b, Some(&area(at)), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None),
                _ => {
                    let back = D2D1_ROUNDED_RECT { rect: area(at), radiusX: 4.0, radiusY: 4.0 };
                    t.FillRoundedRectangle(&back, &brush(Rgba(look::site_color(site), 1.0))?);
                    let line = look::bx(at.x - 4.0, at.y + 1.5, at.w + 8.0, at.h);
                    self.text(&line, &mark.to_string(), 10.0, true, DWRITE_TEXT_ALIGNMENT_CENTER, Rgba(0xffffff, 1.0))?;
                }
            },
        }
        Ok(())
    }

    unsafe fn text(&self, at: &look::Box2, text: &str, size: f64, bold: bool, align: DWRITE_TEXT_ALIGNMENT, color: Rgba) -> Result<()> {
        if at.w <= 4.0 || text.is_empty() {
            return Ok(());
        }
        let weight = if !bold || family(true) == "Arial Black" { DWRITE_FONT_WEIGHT_NORMAL } else { DWRITE_FONT_WEIGHT_SEMI_BOLD };
        let format = self.dw.CreateTextFormat(
            &HSTRING::from(family(bold)), None, weight, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, font_size(size) as f32, w!(""),
        )?;
        format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        format.SetTextAlignment(align)?;
        let dots = self.dw.CreateEllipsisTrimmingSign(&format)?;
        format.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &dots)?;
        let wide: Vec<u16> = text.encode_utf16().collect();
        let layout = self.dw.CreateTextLayout(&wide, &format, at.w as f32, 200.0)?;
        let mut line = [DWRITE_LINE_METRICS::default()];
        let mut n = 0;
        let _ = layout.GetLineMetrics(Some(&mut line), &mut n);
        // The design counts on the baseline being here, whatever the font.
        let y = at.y + size * 0.97 - f64::from(line[0].baseline);
        let brush = self.target.CreateSolidColorBrush(&paint_color(color), None)?;
        self.target.DrawTextLayout(Vector2 { X: at.x as f32, Y: y as f32 }, &layout, &brush, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
        Ok(())
    }
}
