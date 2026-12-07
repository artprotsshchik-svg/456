//! Базовые типы ошибок ядра `roymed_core`.

use thiserror::Error;

/// Унифицированный тип результата для операций ядра.
pub type CoreResult<T> = std::result::Result<T, CoreError>;

/// Ошибки загрузки каталогов, сериализации сохранений и валидации входных данных.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Ошибка десериализации каталога `{file}`: {source}")]
    CatalogDeserialize {
        file: &'static str,
        #[source]
        source: serde_json::Error,
    },

    #[error("Ошибка разбора JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Неизвестный идентификатор {kind}: `{id}`")]
    UnknownId {
        kind: &'static str,
        id: String,
    },

    #[error("Некорректные входные данные: {0}")]
    InvalidInput(String),

    #[error("Некорректное состояние: {0}")]
    InvalidState(String),

    #[error("Неподдерживаемая версия сохранения: {0}")]
    UnsupportedSaveVersion(u32),
}

#[cfg(test)]
mod tests {
    use super::{CoreError, CoreResult};

    #[test]
    fn core_error_displays_and_wraps_serde_error() {
        let err: CoreResult<serde_json::Value> =
            serde_json::from_str("{invalid").map_err(CoreError::from);
        let core_err = err.expect_err("invalid json should produce CoreError");
        assert!(core_err.to_string().contains("Ошибка разбора JSON"));

        let cat_err = CoreError::CatalogDeserialize {
            file: "bees.json",
            source: serde_json::from_str::<serde_json::Value>("[").expect_err("bad json"),
        };
        assert!(cat_err.to_string().contains("bees.json"));

        let id_err = CoreError::UnknownId {
            kind: "BeeSpeciesId",
            id: "unknown_bee".to_owned(),
        };
        assert!(id_err.to_string().contains("unknown_bee"));
    }
}
