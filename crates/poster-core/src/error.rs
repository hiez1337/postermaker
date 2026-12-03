use std::fmt;

/// Единый тип ошибок ядра. Сообщения на русском, их показывают пользователю как есть.
#[derive(Debug, Clone, PartialEq)]
pub enum CoreError {
    /// Некорректные настройки (один или несколько человекочитаемых пунктов).
    Invalid(Vec<String>),
    Image(String),
    Io(String),
    Json(String),
    Cancelled,
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreError::Invalid(items) => write!(f, "{}", items.join("; ")),
            CoreError::Image(e) => write!(f, "Ошибка изображения: {e}"),
            CoreError::Io(e) => write!(f, "Ошибка файла: {e}"),
            CoreError::Json(e) => write!(f, "Ошибка формата проекта: {e}"),
            CoreError::Cancelled => write!(f, "Операция отменена"),
        }
    }
}

impl std::error::Error for CoreError {}

impl From<std::io::Error> for CoreError {
    fn from(e: std::io::Error) -> Self {
        CoreError::Io(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, CoreError>;
