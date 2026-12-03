//! Файлы проектов и пресетов (JSON).

use crate::error::{CoreError, Result};
use crate::settings::PosterSettings;
use std::path::Path;

pub const PROJECT_VERSION: u32 = 1;

/// Проект = настройки + путь к исходному изображению.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectFile {
    pub version: u32,
    pub image_path: Option<String>,
    pub settings: PosterSettings,
}

fn json_err(e: serde_json::Error) -> CoreError {
    CoreError::Json(e.to_string())
}

pub fn save_project(
    path: &Path,
    image_path: Option<String>,
    settings: &PosterSettings,
) -> Result<()> {
    let file = ProjectFile {
        version: PROJECT_VERSION,
        image_path,
        settings: settings.clone(),
    };
    let text = serde_json::to_string_pretty(&file).map_err(json_err)?;
    std::fs::write(path, text).map_err(|e| CoreError::Io(format!("{}: {e}", path.display())))
}

pub fn load_project(path: &Path) -> Result<ProjectFile> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| CoreError::Io(format!("{}: {e}", path.display())))?;
    let file: ProjectFile = serde_json::from_str(&text).map_err(json_err)?;
    if file.version > PROJECT_VERSION {
        return Err(CoreError::Json(format!(
            "Проект создан в более новой версии программы (формат {}, поддерживается {})",
            file.version, PROJECT_VERSION
        )));
    }
    Ok(file)
}

/// Пресет = только настройки, без привязки к изображению.
pub fn save_preset(path: &Path, settings: &PosterSettings) -> Result<()> {
    let text = serde_json::to_string_pretty(settings).map_err(json_err)?;
    std::fs::write(path, text).map_err(|e| CoreError::Io(format!("{}: {e}", path.display())))
}

pub fn load_preset(path: &Path) -> Result<PosterSettings> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| CoreError::Io(format!("{}: {e}", path.display())))?;
    serde_json::from_str(&text).map_err(json_err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{MarkKind, Paper};

    #[test]
    fn project_roundtrip_and_camel_case() {
        let mut s = PosterSettings::default();
        s.paper = Paper::A3;
        s.marks = MarkKind::Circle;
        let dir = std::env::temp_dir().join("postermaker_proj_test");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("a.json");
        save_project(&p, Some("C:/img.jpg".into()), &s).unwrap();
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains("\"posterWidthMm\""));
        assert!(text.contains("\"a3\""));
        let back = load_project(&p).unwrap();
        assert_eq!(back.settings, s);
        assert_eq!(back.image_path.as_deref(), Some("C:/img.jpg"));
    }

    #[test]
    fn old_files_without_new_fields_still_load() {
        let dir = std::env::temp_dir().join("postermaker_proj_test2");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("old.json");
        std::fs::write(
            &p,
            r#"{"version":1,"imagePath":null,"settings":{"paper":"a2"}}"#,
        )
        .unwrap();
        let f = load_project(&p).unwrap();
        assert_eq!(f.settings.paper, Paper::A2);
        assert_eq!(f.settings.overlap_mm, PosterSettings::default().overlap_mm);
    }

    #[test]
    fn future_version_is_rejected() {
        let dir = std::env::temp_dir().join("postermaker_proj_test3");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("new.json");
        std::fs::write(&p, r#"{"version":99,"imagePath":null,"settings":{}}"#).unwrap();
        assert!(load_project(&p).is_err());
    }
}
