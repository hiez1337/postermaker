//! Минимальный писатель многостраничного PDF без внешних зависимостей.
//! На странице: заливка фона, одно JPEG-изображение (DCT) и векторная разметка.
//! Координаты на входе в мм от левого верхнего угла страницы.

use crate::layout::Rect;
use crate::markup::Primitive;
use crate::settings::parse_hex;
use std::io::{self, Write};

const PT_PER_MM: f64 = 72.0 / 25.4;

pub struct PdfImage {
    /// Готовые JPEG-байты (RGB).
    pub jpeg: Vec<u8>,
    pub px_w: u32,
    pub px_h: u32,
    /// Куда поставить на странице, мм.
    pub rect: Rect,
}

pub struct PdfPage {
    pub width_mm: f64,
    pub height_mm: f64,
    /// Залить прямоугольник цветом (фон окна постера).
    pub background: Option<(Rect, [u8; 3])>,
    pub image: Option<PdfImage>,
    pub primitives: Vec<Primitive>,
}

struct Counter<W: Write> {
    inner: W,
    n: usize,
}

impl<W: Write> Write for Counter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let k = self.inner.write(buf)?;
        self.n += k;
        Ok(k)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

fn pt(mm: f64) -> f64 {
    mm * PT_PER_MM
}

fn rgb(c: &str) -> [f64; 3] {
    let v = parse_hex(c).unwrap_or([0, 0, 0]);
    [
        v[0] as f64 / 255.0,
        v[1] as f64 / 255.0,
        v[2] as f64 / 255.0,
    ]
}

/// Содержимое страницы (content stream).
fn content_stream(page: &PdfPage) -> String {
    use std::fmt::Write as _;
    let h = page.height_mm;
    let mut s = String::new();

    if let Some((r, c)) = &page.background {
        let col = [
            c[0] as f64 / 255.0,
            c[1] as f64 / 255.0,
            c[2] as f64 / 255.0,
        ];
        let _ = writeln!(
            s,
            "q {:.4} {:.4} {:.4} rg {:.3} {:.3} {:.3} {:.3} re f Q",
            col[0],
            col[1],
            col[2],
            pt(r.x),
            pt(h - r.bottom()),
            pt(r.w),
            pt(r.h)
        );
    }
    if let Some(img) = &page.image {
        let r = img.rect;
        let _ = writeln!(
            s,
            "q {:.3} 0 0 {:.3} {:.3} {:.3} cm /Im0 Do Q",
            pt(r.w),
            pt(r.h),
            pt(r.x),
            pt(h - r.bottom())
        );
    }
    for p in &page.primitives {
        match p {
            Primitive::Line {
                x1,
                y1,
                x2,
                y2,
                width,
                color,
                dash,
            } => {
                let c = rgb(color);
                let _ = write!(
                    s,
                    "q {:.4} {:.4} {:.4} RG {:.3} w 1 J ",
                    c[0],
                    c[1],
                    c[2],
                    pt(*width)
                );
                if let Some((a, b)) = dash {
                    let _ = write!(s, "[{:.3} {:.3}] 0 d ", pt(*a), pt(*b));
                }
                let _ = writeln!(
                    s,
                    "{:.3} {:.3} m {:.3} {:.3} l S Q",
                    pt(*x1),
                    pt(h - *y1),
                    pt(*x2),
                    pt(h - *y2)
                );
            }
            Primitive::Circle {
                cx,
                cy,
                r,
                width,
                color,
                fill,
            } => {
                let c = rgb(color);
                let (x, y, r) = (pt(*cx), pt(h - *cy), pt(*r));
                let k = 0.552_284_749_8 * r;
                let _ = write!(
                    s,
                    "q {:.4} {:.4} {:.4} RG {:.4} {:.4} {:.4} rg {:.3} w ",
                    c[0],
                    c[1],
                    c[2],
                    c[0],
                    c[1],
                    c[2],
                    pt(*width)
                );
                let _ = writeln!(
                    s,
                    "{:.3} {:.3} m {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c \
                     {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c h {} Q",
                    x + r, y,
                    x + r, y + k, x + k, y + r, x, y + r,
                    x - k, y + r, x - r, y + k, x - r, y,
                    x - r, y - k, x - k, y - r, x, y - r,
                    x + k, y - r, x + r, y - k, x + r, y,
                    if *fill { "B" } else { "S" }
                );
            }
        }
    }
    s
}

pub fn write_pdf<W: Write>(out: W, pages: &[PdfPage]) -> io::Result<()> {
    let mut w = Counter { inner: out, n: 0 };

    // Нумерация объектов: 1 — каталог, 2 — список страниц, дальше для каждой страницы
    // page, content и (если есть изображение) image.
    let mut next_id = 3usize;
    struct Ids {
        page: usize,
        content: usize,
        image: Option<usize>,
    }
    let ids: Vec<Ids> = pages
        .iter()
        .map(|p| {
            let page = next_id;
            let content = next_id + 1;
            next_id += 2;
            let image = if p.image.is_some() {
                next_id += 1;
                Some(next_id - 1)
            } else {
                None
            };
            Ids {
                page,
                content,
                image,
            }
        })
        .collect();
    let total_objects = next_id - 1;
    let mut offsets = vec![0usize; total_objects + 1]; // индекс = номер объекта

    w.write_all(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n")?;

    offsets[1] = w.n;
    write!(w, "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n")?;

    offsets[2] = w.n;
    let kids: Vec<String> = ids.iter().map(|i| format!("{} 0 R", i.page)).collect();
    write!(
        w,
        "2 0 obj\n<< /Type /Pages /Kids [{}] /Count {} >>\nendobj\n",
        kids.join(" "),
        pages.len()
    )?;

    for (page, id) in pages.iter().zip(&ids) {
        let xobj = match id.image {
            Some(i) => format!("/XObject << /Im0 {i} 0 R >>"),
            None => String::new(),
        };
        offsets[id.page] = w.n;
        write!(
            w,
            "{} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.3} {:.3}] /Resources << {} >> /Contents {} 0 R >>\nendobj\n",
            id.page,
            pt(page.width_mm),
            pt(page.height_mm),
            xobj,
            id.content
        )?;

        let content = content_stream(page);
        offsets[id.content] = w.n;
        write!(
            w,
            "{} 0 obj\n<< /Length {} >>\nstream\n",
            id.content,
            content.len()
        )?;
        w.write_all(content.as_bytes())?;
        write!(w, "endstream\nendobj\n")?;

        if let (Some(img), Some(iid)) = (&page.image, id.image) {
            offsets[iid] = w.n;
            write!(
                w,
                "{} 0 obj\n<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
                iid, img.px_w, img.px_h, img.jpeg.len()
            )?;
            w.write_all(&img.jpeg)?;
            write!(w, "\nendstream\nendobj\n")?;
        }
    }

    let xref_pos = w.n;
    write!(w, "xref\n0 {}\n0000000000 65535 f \n", total_objects + 1)?;
    for off in offsets.iter().skip(1) {
        writeln!(w, "{:010} 00000 n ", off)?;
    }
    write!(
        w,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
        total_objects + 1,
        xref_pos
    )?;
    w.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(with_image: bool) -> PdfPage {
        PdfPage {
            width_mm: 210.0,
            height_mm: 297.0,
            background: Some((Rect::new(5.0, 5.0, 200.0, 287.0), [255, 255, 255])),
            image: if with_image {
                Some(PdfImage {
                    jpeg: vec![0xFF, 0xD8, 0xFF, 0xD9],
                    px_w: 1,
                    px_h: 1,
                    rect: Rect::new(5.0, 5.0, 100.0, 100.0),
                })
            } else {
                None
            },
            primitives: vec![
                Primitive::Line {
                    x1: 5.0,
                    y1: 5.0,
                    x2: 100.0,
                    y2: 5.0,
                    width: 0.25,
                    color: "#FF0000".into(),
                    dash: Some((2.0, 1.5)),
                },
                Primitive::Circle {
                    cx: 50.0,
                    cy: 50.0,
                    r: 3.0,
                    width: 0.25,
                    color: "#0000FF".into(),
                    fill: false,
                },
            ],
        }
    }

    #[test]
    fn xref_offsets_point_at_objects() {
        let mut buf = Vec::new();
        write_pdf(&mut buf, &[page(true), page(false), page(true)]).unwrap();
        let text = String::from_utf8_lossy(&buf).to_string();
        assert!(text.starts_with("%PDF-1.4"));
        assert!(text.trim_end().ends_with("%%EOF"));

        // startxref указывает на слово «xref»
        let sx = text.rfind("startxref\n").unwrap();
        let pos: usize = text[sx + 10..].lines().next().unwrap().parse().unwrap();
        assert_eq!(&buf[pos..pos + 4], b"xref");

        // каждая запись xref указывает на «N 0 obj»
        let xref = String::from_utf8_lossy(&buf[pos..]).to_string();
        let mut lines = xref.lines();
        lines.next(); // xref
        let count: usize = lines
            .next()
            .unwrap()
            .split(' ')
            .nth(1)
            .unwrap()
            .parse()
            .unwrap();
        lines.next(); // свободная запись
        for id in 1..count {
            let off: usize = lines.next().unwrap()[..10].parse().unwrap();
            let expect = format!("{id} 0 obj");
            assert_eq!(
                &buf[off..off + expect.len()],
                expect.as_bytes(),
                "объект {id}"
            );
        }
        // 3 страницы: 2 + 3*2 + 2 изображения = 10 объектов
        assert_eq!(count, 11);
    }
}
