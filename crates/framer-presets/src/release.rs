use crate::{Dist, ReleasePlz};
use framer::{Preset, Project, TomlKeys};

/// Release automation, off by default: release PRs and tags with
/// [`ReleasePlz`], and binary releases with [`Dist`].
///
/// Pass it to [`crate::RustMonorepo::release`], which also pins `cargo-dist`,
/// adds the `dist-*` tasks and checks the release workflow in CI. In a
/// repository that keeps its own tasks and CI, apply it on its own instead: it
/// then generates the release-plz files, `dist-workspace.toml` and the
/// `[profile.dist]` build profile, and leaves installing dist and running
/// `dist generate --check` to the repository.
#[derive(Clone, Debug, Default)]
pub struct Release {
    release_plz: Option<ReleasePlz>,
    dist: Option<Dist>,
}

impl Release {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn release_plz(mut self, release_plz: ReleasePlz) -> Self {
        self.release_plz = Some(release_plz);
        self
    }

    pub fn dist(mut self, dist: Dist) -> Self {
        self.dist = Some(dist);
        self
    }

    pub(crate) fn dist_config(&self) -> Option<&Dist> {
        self.dist.as_ref()
    }

    pub(crate) fn add_config(&self, project: &mut Project) {
        if let Some(release_plz) = &self.release_plz {
            release_plz.apply(project);
        }
        if let Some(dist) = &self.dist {
            project.add(dist.config());
        }
    }
}

impl Preset for Release {
    fn apply(self, project: &mut Project) {
        if self.dist.is_some() {
            project
                .add(TomlKeys::new("Cargo.toml").set_item("profile.dist", Dist::profile_table()));
        }
        self.add_config(project);
    }
}
