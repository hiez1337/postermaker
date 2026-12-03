#![cfg_attr(test, allow(clippy::field_reassign_with_default))]

//! poster-core — ядро PosterMaker без GUI.
//!
//! * [`settings`]   — настройки проекта (всё в мм);
//! * [`layout`]     — раскладка на листы, режимы Fit/Fill/Stretch, соответствие пикселей и мм;
//! * [`markup`]     — линии разреза, метки, нумерация как векторные примитивы;
//! * [`bundle`]     — раскладка + разметка для предпросмотра одним вызовом;
//! * [`render`]     — растеризация листов;
//! * [`export`]     — PNG по листам и многостраничный PDF;
//! * [`pdfwriter`]  — минимальный писатель PDF;
//! * [`project`]    — проекты и пресеты (JSON).

pub mod bundle;
pub mod error;
pub mod export;
pub mod image_io;
pub mod layout;
pub mod markup;
pub mod pdfwriter;
pub mod render;
pub mod settings;
pub mod units;

#[cfg(feature = "serde")]
pub mod project;

pub use bundle::{build_bundle, LayoutBundle};
pub use error::{CoreError, Result};
pub use image::RgbImage;
pub use layout::{Layout, PosterCalculator, Rect, Sheet};
pub use settings::PosterSettings;
