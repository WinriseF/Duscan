use std::path::Path;

use anyhow::Result;
use globset::{Glob, GlobSet, GlobSetBuilder};

use super::platform::default_excludes;

pub struct Filters {
    globset: GlobSet,
    include_hidden: bool,
}

impl Filters {
    pub fn new(patterns: &[String], include_hidden: bool) -> Result<Self> {
        let mut builder = GlobSetBuilder::new();
        for pattern in default_excludes()
            .iter()
            .map(|value| value.to_string())
            .chain(patterns.iter().cloned())
        {
            builder.add(Glob::new(&pattern)?);
        }
        Ok(Self {
            globset: builder.build()?,
            include_hidden,
        })
    }

    pub fn is_excluded(&self, path: &Path) -> bool {
        if !self.include_hidden && is_hidden(path) {
            return true;
        }
        self.globset.is_match(path) || matches_directory_pattern(&self.globset, path)
    }
}

fn matches_directory_pattern(globset: &GlobSet, path: &Path) -> bool {
    let mut candidate = path.as_os_str().to_os_string();
    candidate.push(std::path::MAIN_SEPARATOR.to_string());
    globset.is_match(candidate)
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.starts_with('.'))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::Filters;

    #[test]
    fn matches_user_glob() {
        let filters = Filters::new(&["**/target/**".to_string()], true).unwrap();
        assert!(filters.is_excluded(Path::new("foo/target/bar")));
    }
}
