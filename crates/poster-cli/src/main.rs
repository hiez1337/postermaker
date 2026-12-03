use clap::Parser;
use poster_core::build_bundle;
use poster_core::export::{export_pdf, export_pngs, ExportOptions};
use poster_core::image_io::load_image;
use poster_core::project::load_project;
use poster_core::settings::{MarkKind, Orientation, Paper, PosterSettings, ScaleMode};
use poster_core::units::{parse_size, Unit};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

/// PosterMaker: разбивает изображение на листы для печати постера.
#[derive(Parser, Debug)]
#[command(name = "postermaker-cli", version, about)]
struct Args {
    /// Исходное изображение (JPG, PNG, BMP, WEBP, TIFF, GIF)
    input: PathBuf,

    /// Куда сохранить: файл .pdf или папка для PNG-листов
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Файл проекта (.json): взять из него настройки, остальные флаги их переопределят
    #[arg(long)]
    project: Option<PathBuf>,

    /// Размер постера, например 50x70cm, 20x30in, 600x900mm
    #[arg(long)]
    size: Option<String>,

    /// Формат бумаги: a5, a4, a3, a2, a1, letter, legal
    #[arg(long)]
    paper: Option<String>,

    /// Альбомная ориентация листа
    #[arg(long)]
    landscape: bool,

    /// Перекрытие листов, мм
    #[arg(long)]
    overlap: Option<f64>,

    /// Непечатаемое поле листа, мм
    #[arg(long)]
    margin: Option<f64>,

    /// Режим масштабирования: fit, fill, stretch
    #[arg(long)]
    mode: Option<String>,

    /// Метки совмещения: cross, corner, circle, none
    #[arg(long)]
    marks: Option<String>,

    /// Не рисовать линии разреза
    #[arg(long)]
    no_cut_lines: bool,

    /// Не рисовать нумерацию листов
    #[arg(long)]
    no_numbers: bool,

    /// DPI экспорта (0 = по разрешению исходника)
    #[arg(long)]
    dpi: Option<u32>,

    /// Качество JPEG в PDF, 10..100
    #[arg(long)]
    quality: Option<u8>,

    /// Только показать раскладку, ничего не сохранять
    #[arg(long)]
    info: bool,
}

fn build_settings(a: &Args) -> Result<PosterSettings, String> {
    let mut s = match &a.project {
        Some(p) => load_project(p).map_err(|e| e.to_string())?.settings,
        None => PosterSettings::default(),
    };
    if let Some(sz) = &a.size {
        let dpi = if s.export_dpi > 0 {
            s.export_dpi as f64
        } else {
            300.0
        };
        let (w, h) = parse_size(sz, Unit::Cm, dpi)?;
        s.poster_width_mm = w;
        s.poster_height_mm = h;
    }
    if let Some(p) = &a.paper {
        s.paper = Paper::parse(p).ok_or_else(|| format!("Неизвестный формат бумаги: {p}"))?;
    }
    if a.landscape {
        s.orientation = Orientation::Landscape;
    }
    if let Some(v) = a.overlap {
        s.overlap_mm = v;
    }
    if let Some(v) = a.margin {
        s.margin_mm = v;
    }
    if let Some(m) = &a.mode {
        s.scale_mode = ScaleMode::parse(m).ok_or_else(|| format!("Неизвестный режим: {m}"))?;
    }
    if let Some(m) = &a.marks {
        s.marks = MarkKind::parse(m).ok_or_else(|| format!("Неизвестный тип меток: {m}"))?;
    }
    if a.no_cut_lines {
        s.cut_lines = false;
    }
    if a.no_numbers {
        s.numbers = false;
    }
    if let Some(d) = a.dpi {
        s.export_dpi = d;
    }
    if let Some(q) = a.quality {
        s.jpeg_quality = q;
    }
    Ok(s)
}

fn run() -> Result<(), String> {
    let args = Args::parse();
    let settings = build_settings(&args)?;

    eprintln!("Загрузка {} ...", args.input.display());
    let img = load_image(&args.input).map_err(|e| e.to_string())?;
    let bundle = build_bundle(&settings, img.dimensions()).map_err(|e| e.to_string())?;
    let l = &bundle.layout;
    eprintln!(
        "Изображение: {}x{} px | Постер: {:.0}x{:.0} мм | Лист: {:.0}x{:.0} мм",
        img.width(),
        img.height(),
        l.poster_width_mm,
        l.poster_height_mm,
        l.paper_width_mm,
        l.paper_height_mm
    );
    eprintln!(
        "Листов: {} x {} = {} | Разрешение при печати: ~{:.0} DPI",
        l.cols,
        l.rows,
        l.sheets.len(),
        bundle.effective_dpi
    );
    for w in &bundle.warnings {
        eprintln!("Внимание: {w}");
    }
    if args.info {
        return Ok(());
    }

    let stem = args
        .input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("poster")
        .to_string();
    let output = args
        .output
        .clone()
        .unwrap_or_else(|| PathBuf::from(format!("{stem}.pdf")));
    let opts = ExportOptions {
        dpi: settings.export_dpi,
        jpeg_quality: settings.jpeg_quality,
    };
    let cancel = AtomicBool::new(false);
    let progress = |done: usize, total: usize| {
        eprint!("\rЭкспорт: {done}/{total}");
        let _ = std::io::stderr().flush();
    };

    let is_pdf = output
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("pdf"))
        .unwrap_or(false);
    if is_pdf {
        export_pdf(&img, &settings, &output, opts, &progress, &cancel)
            .map_err(|e| e.to_string())?;
        eprintln!("\nГотово: {}", output.display());
    } else {
        let files = export_pngs(
            &img,
            &settings,
            Path::new(&output),
            &stem,
            opts,
            &progress,
            &cancel,
        )
        .map_err(|e| e.to_string())?;
        eprintln!("\nГотово: {} файлов в {}", files.len(), output.display());
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Ошибка: {e}");
            ExitCode::FAILURE
        }
    }
}
