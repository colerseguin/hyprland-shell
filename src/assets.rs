use std::{borrow::Cow, path::PathBuf};

use gpui::{AssetSource, SharedString};

pub struct Assets {
    base: PathBuf,
}

impl Assets {
    pub fn new() -> Self {
        Self {
            base: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets"),
        }
    }
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        std::fs::read(self.base.join(path))
            .map(|data| Some(Cow::Owned(data)))
            .map_err(Into::into)
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(std::fs::read_dir(self.base.join(path))?
            .filter_map(|entry| {
                Some(SharedString::from(
                    entry.ok()?.file_name().to_string_lossy().into_owned(),
                ))
            })
            .collect())
    }
}
