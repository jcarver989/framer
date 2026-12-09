use framer::github::Step;
use std::collections::BTreeSet;

/// apt packages a job installs, with the downloaded `.deb` files cached
/// between runs.
#[derive(Clone, Debug, Default)]
pub(crate) struct AptPackages(BTreeSet<String>);

impl AptPackages {
    pub(crate) fn extend<T: Into<String>>(&mut self, packages: impl IntoIterator<Item = T>) {
        self.0.extend(packages.into_iter().map(Into::into));
    }

    /// The steps that install the packages through `cache`, an
    /// `actions/cache` reference.
    pub(crate) fn steps(&self, cache: &str) -> Vec<Step> {
        if self.0.is_empty() {
            return Vec::new();
        }
        let packages = self
            .0
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(" ");
        let linux = "runner.os == 'Linux'";
        vec![
            // The key hashes the file names of the `.deb` files apt would
            // download, which include each package's version and architecture,
            // so it changes exactly when the downloads do.
            Step::run(format!(
                "sudo apt-get update\n\
                 apt-get install --print-uris -qq {packages} > \"$RUNNER_TEMP/apt-packages\"\n\
                 echo \"key=apt-$(cut -d ' ' -f 2 \"$RUNNER_TEMP/apt-packages\" | sort | sha256sum | cut -d ' ' -f 1)\" >> \"$GITHUB_OUTPUT\"\n"
            ))
            .name("Resolve apt packages")
            .id("apt")
            .condition(linux),
            // apt's `partial/` directory is root-owned and unreadable, which breaks saving it.
            Step::uses(cache)
                .name("Cache downloaded apt packages")
                .condition(linux)
                .with("path", "~/apt-archives/*.deb")
                .with("key", "${{ steps.apt.outputs.key }}"),
            // A full install, rather than unpacking cached files, so maintainer scripts run.
            Step::run(format!(
                "mkdir -p ~/apt-archives/partial\n\
                 sudo apt-get install --yes -o Dir::Cache::Archives=\"$HOME/apt-archives\" {packages}\n"
            ))
            .name("Install apt packages")
            .condition(linux),
        ]
    }
}
