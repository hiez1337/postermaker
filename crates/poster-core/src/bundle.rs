//! Готовый «пакет» для предпросмотра: раскладка + разметка каждого листа + предупреждения.
//! Именно его UI получает одной командой и рисует без собственной математики.

use crate::error::Result;
use crate::layout::{Layout, PosterCalculator, Rect};
use crate::markup::{overlap_zones, sheet_markup, Primitive};
use crate::settings::PosterSettings;

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct SheetMarkup {
    pub primitives: Vec<Primitive>,
    pub overlap_zones: Vec<Rect>,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct LayoutBundle {
    pub layout: Layout,
    /// По одному элементу на лист, в том же порядке, что и `layout.sheets`.
    pub sheets: Vec<SheetMarkup>,
    pub effective_dpi: f64,
    pub warnings: Vec<String>,
}

pub const LOW_DPI_WARNING: f64 = 100.0;
pub const MANY_SHEETS_WARNING: usize = 200;

pub fn build_bundle(s: &PosterSettings, image_px: (u32, u32)) -> Result<LayoutBundle> {
    let layout = PosterCalculator::compute(s, image_px)?;
    let sheets = layout
        .sheets
        .iter()
        .map(|sh| SheetMarkup {
            primitives: sheet_markup(&layout, s, sh),
            overlap_zones: overlap_zones(&layout, s, sh),
        })
        .collect();
    let effective_dpi = PosterCalculator::effective_dpi(&layout, image_px);

    let mut warnings = Vec::new();
    if effective_dpi < LOW_DPI_WARNING {
        warnings.push(format!(
            "Низкое разрешение: около {:.0} DPI при печати. Изображение может выглядеть размытым.",
            effective_dpi
        ));
    }
    if layout.sheets.len() > MANY_SHEETS_WARNING {
        warnings.push(format!("Очень много листов: {}", layout.sheets.len()));
    }

    Ok(LayoutBundle {
        layout,
        sheets,
        effective_dpi,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_is_consistent() {
        let s = PosterSettings::default();
        let b = build_bundle(&s, (5000, 7000)).unwrap();
        assert_eq!(b.sheets.len(), b.layout.sheets.len());
        assert!(b.effective_dpi > 0.0);
    }

    #[test]
    fn low_dpi_triggers_warning() {
        let s = PosterSettings::default(); // 50x70 см
        let b = build_bundle(&s, (500, 700)).unwrap();
        assert!(b.effective_dpi < LOW_DPI_WARNING);
        assert!(b.warnings.iter().any(|w| w.contains("Низкое разрешение")));
        let ok = build_bundle(&s, (6000, 8400)).unwrap();
        assert!(ok.warnings.is_empty());
    }
}
