//! One picture of the game window, taken with the ordinary Windows screen copy (GDI) when
//! the user presses a hotkey, and the text on it, read by Windows' own text recognition.
//!
//! The picture stays in memory and is dropped after reading; nothing is saved or sent.
//! The game itself is not touched: no memory, no files, no injected code, no input.

/// A picture in BGRA, rows from the top, and where it was on the screen (physical pixels).
pub struct Shot {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

/// A rectangle in pixels of the picture.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Area {
    pub fn height(&self) -> f32 {
        self.bottom - self.top
    }

    pub fn center_y(&self) -> f32 {
        (self.top + self.bottom) / 2.0
    }

    pub fn union(self, o: Self) -> Self {
        Self {
            left: self.left.min(o.left),
            top: self.top.min(o.top),
            right: self.right.max(o.right),
            bottom: self.bottom.max(o.bottom),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    pub text: String,
    pub area: Area,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextLine {
    pub words: Vec<Word>,
}

#[derive(Debug, thiserror::Error)]
pub enum ScreenError {
    #[error("the game window is not in front")]
    GameNotInFront,
    #[error("cannot copy the game window: {0}")]
    Copy(String),
    #[error("Windows text recognition failed: {0}")]
    Ocr(String),
}

impl Shot {
    /// The picture enlarged `k` times (bilinear): small text is read better.
    pub fn enlarged(&self, k: f32) -> Self {
        let (w, h) = (self.width as usize, self.height as usize);
        let (nw, nh) = (((w as f32 * k) as usize).max(1), ((h as f32 * k) as usize).max(1));
        let mut out = vec![255u8; nw * nh * 4];
        for y in 0..nh {
            let sy = ((y as f32 + 0.5) / k - 0.5).clamp(0.0, (h - 1) as f32);
            let (y0, fy) = (sy as usize, sy.fract());
            let y1 = (y0 + 1).min(h - 1);
            for x in 0..nw {
                let sx = ((x as f32 + 0.5) / k - 0.5).clamp(0.0, (w - 1) as f32);
                let (x0, fx) = (sx as usize, sx.fract());
                let x1 = (x0 + 1).min(w - 1);
                for c in 0..3 {
                    let at = |x: usize, y: usize| f32::from(self.bgra[(y * w + x) * 4 + c]);
                    let a = at(x0, y0) * (1.0 - fx) + at(x1, y0) * fx;
                    let b = at(x0, y1) * (1.0 - fx) + at(x1, y1) * fx;
                    out[(y * nw + x) * 4 + c] = (a * (1.0 - fy) + b * fy) as u8;
                }
            }
        }
        Self {
            left: self.left,
            top: self.top,
            width: nw as u32,
            height: nh as u32,
            bgra: out,
        }
    }

    /// A part of the picture.
    pub fn crop(&self, a: Area) -> Self {
        let x0 = (a.left.max(0.0) as u32).min(self.width.saturating_sub(1));
        let y0 = (a.top.max(0.0) as u32).min(self.height.saturating_sub(1));
        let x1 = (a.right.max(0.0) as u32).clamp(x0 + 1, self.width);
        let y1 = (a.bottom.max(0.0) as u32).clamp(y0 + 1, self.height);
        let mut bgra = Vec::with_capacity(((x1 - x0) * (y1 - y0) * 4) as usize);
        for y in y0..y1 {
            let i = ((y * self.width + x0) * 4) as usize;
            bgra.extend_from_slice(&self.bgra[i..i + ((x1 - x0) * 4) as usize]);
        }
        Self {
            left: self.left + x0 as i32,
            top: self.top + y0 as i32,
            width: x1 - x0,
            height: y1 - y0,
            bgra,
        }
    }
}

#[cfg(windows)]
pub use imp::{capture_game, languages, read_text};

#[cfg(windows)]
mod imp {
    use windows::Globalization::Language;
    use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::DataWriter;
    use windows::Win32::Foundation::{POINT, RECT};
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC, SRCCOPY, SelectObject,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, GetForegroundWindow};
    use windows::core::HSTRING;

    use super::{Area, ScreenError, Shot, TextLine, Word};

    /// Copies what the game window shows. Only while that window is in front.
    pub fn capture_game() -> Result<Shot, ScreenError> {
        if !crate::window::game_is_foreground() {
            return Err(ScreenError::GameNotInFront);
        }
        let failed = |what: &str| ScreenError::Copy(what.to_owned());
        // SAFETY: plain GDI calls; every object created here is released below, and the
        // pixel buffer holds exactly width * height * 4 bytes.
        unsafe {
            let hwnd = GetForegroundWindow();
            let mut r = RECT::default();
            GetClientRect(hwnd, &mut r).map_err(|e| ScreenError::Copy(e.to_string()))?;
            let mut origin = POINT::default();
            if !ClientToScreen(hwnd, &mut origin).as_bool() {
                return Err(failed("window position"));
            }
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            if w < 320 || h < 200 {
                return Err(failed("the window is too small or minimised"));
            }
            let screen = GetDC(None);
            let mem = CreateCompatibleDC(Some(screen));
            let bmp = CreateCompatibleBitmap(screen, w, h);
            let old = SelectObject(mem, bmp.into());
            let copied = BitBlt(mem, 0, 0, w, h, Some(screen), origin.x, origin.y, SRCCOPY);
            SelectObject(mem, old);
            let mut bgra = vec![0u8; w as usize * h as usize * 4];
            let mut info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let lines = GetDIBits(
                mem,
                bmp,
                0,
                h as u32,
                Some(bgra.as_mut_ptr().cast()),
                &mut info,
                DIB_RGB_COLORS,
            );
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mem);
            ReleaseDC(None, screen);
            copied.map_err(|e| ScreenError::Copy(e.to_string()))?;
            if lines != h {
                return Err(failed("pixels"));
            }
            Ok(Shot {
                left: origin.x,
                top: origin.y,
                width: w as u32,
                height: h as u32,
                bgra,
            })
        }
    }

    /// Languages Windows can read on this PC (`en-US`, `ru`).
    pub fn languages() -> Vec<String> {
        OcrEngine::AvailableRecognizerLanguages()
            .map(|l| {
                l.into_iter()
                    .filter_map(|l| Some(l.LanguageTag().ok()?.to_string_lossy()))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The text on the picture, read in one of [`languages`]. Blocks; call it on a worker
    /// thread.
    pub fn read_text(shot: &Shot, language: &str) -> Result<Vec<TextLine>, ScreenError> {
        read(shot, language).map_err(|e| ScreenError::Ocr(e.to_string()))
    }

    fn read(shot: &Shot, language: &str) -> windows::core::Result<Vec<TextLine>> {
        let engine = OcrEngine::TryCreateFromLanguage(&Language::CreateLanguage(&HSTRING::from(language))?)?;
        let writer = DataWriter::new()?;
        writer.WriteBytes(&shot.bgra)?;
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
            &writer.DetachBuffer()?,
            BitmapPixelFormat::Bgra8,
            shot.width as i32,
            shot.height as i32,
        )?;
        let result = engine.RecognizeAsync(&bitmap)?.join()?;
        let mut out = Vec::new();
        for line in result.Lines()? {
            let mut words = Vec::new();
            for w in line.Words()? {
                let r = w.BoundingRect()?;
                words.push(Word {
                    text: w.Text()?.to_string_lossy(),
                    area: Area {
                        left: r.X,
                        top: r.Y,
                        right: r.X + r.Width,
                        bottom: r.Y + r.Height,
                    },
                });
            }
            out.push(TextLine { words });
        }
        Ok(out)
    }
}

#[cfg(not(windows))]
pub fn capture_game() -> Result<Shot, ScreenError> {
    Err(ScreenError::GameNotInFront)
}

#[cfg(not(windows))]
pub fn languages() -> Vec<String> {
    Vec::new()
}

#[cfg(not(windows))]
pub fn read_text(_shot: &Shot, _language: &str) -> Result<Vec<TextLine>, ScreenError> {
    Ok(Vec::new())
}
