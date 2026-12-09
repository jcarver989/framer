use crate::apt::AptPackages;
use crate::tasks::TaskRunner;
use framer::github::{self, Job, Step};

const CACHE: &str = "actions/cache@v6";
const MISE: &str = "jdx/mise-action@v5.2.10";
const RUST_CACHE: &str = "Swatinem/rust-cache@v2";

/// `.github/workflows/ci.yml`: formatting, Clippy, tests, docs and the
/// generated-files check, each using the preset's task runner. Tools come from
/// `.tool-versions` or `mise.toml` through mise, and Rust from `rust-toolchain.toml`.
///
/// Builds on [`framer::github::Ci`], adding the preset's jobs and the steps
/// every job that compiles shares.
#[derive(Clone, Debug)]
pub struct Ci {
    matrix: Vec<String>,
    apt_packages: AptPackages,
    setup: Vec<Step>,
    jobs: Vec<CiJob>,
    framer_check: bool,
}

#[derive(Clone, Debug)]
enum CiJob {
    Plain(Job),
    Compiling(CompilingJob),
}

impl Default for Ci {
    fn default() -> Self {
        Self::new()
    }
}

impl Ci {
    /// Tests on `ubuntu-latest`, with the generated-files check.
    pub fn new() -> Self {
        Self {
            matrix: vec!["ubuntu-latest".into()],
            apt_packages: AptPackages::default(),
            setup: Vec::new(),
            jobs: Vec::new(),
            framer_check: true,
        }
    }

    /// The runners matrix jobs, such as the tests, run on, replacing `ubuntu-latest`.
    pub fn matrix<T: Into<String>>(mut self, runners: impl IntoIterator<Item = T>) -> Self {
        self.matrix = runners.into_iter().map(Into::into).collect();
        self
    }

    /// apt packages, such as system libraries, to install on Linux runners in
    /// every job that compiles, before the [`Ci::setup`] steps. The downloaded
    /// packages are cached until GitHub updates the runner image.
    pub fn apt_packages<T: Into<String>>(mut self, packages: impl IntoIterator<Item = T>) -> Self {
        self.apt_packages.extend(packages);
        self
    }

    /// A step to run before building in every job that compiles, such as
    /// installing a tool.
    pub fn setup(mut self, step: Step) -> Self {
        self.setup.push(step);
        self
    }

    /// Adds a job, replacing the preset's job with the same id.
    pub fn job(mut self, job: Job) -> Self {
        self.jobs.push(CiJob::Plain(job));
        self
    }

    /// Adds a job that compiles the workspace, so it caches builds and runs
    /// the [`Ci::setup`] steps first, replacing the preset's job with the same id.
    pub fn compiling_job(mut self, job: CompilingJob) -> Self {
        self.jobs.push(CiJob::Compiling(job));
        self
    }

    /// Leaves the generated-files check out of CI, for when CI can't fetch
    /// the `.framer/` crate's dependencies. The `framer-check` task still works locally.
    pub fn without_framer_check(mut self) -> Self {
        self.framer_check = false;
        self
    }

    pub(crate) fn workflow(&self, runner: TaskRunner) -> github::Ci {
        let test = CompilingJob::new("test", "Test", "test-ci")
            .timeout_minutes(30)
            .runs_on_matrix()
            .step(
                Step::uses("actions/upload-artifact@v7")
                    .name("Upload test results")
                    .condition("always()")
                    .with("name", "test-results-${{ runner.os }}")
                    .with("path", "target/nextest/ci/junit.xml")
                    .with("if-no-files-found", "ignore"),
            );
        let compiling = [
            CompilingJob::new("lint", "Clippy", "lint"),
            test,
            CompilingJob::new("docs", "Docs", "doc-check").timeout_minutes(15),
        ];
        let mut ci = github::Ci::new().matrix(self.matrix.clone()).job(task_job(
            runner,
            "fmt",
            "Formatting",
            "fmt-check",
            15,
        ));
        ci = compiling
            .iter()
            .fold(ci, |ci, job| ci.job(self.build(runner, job)));
        ci = if self.framer_check {
            ci.job(task_job(
                runner,
                "framer",
                "Generated files",
                "framer-check",
                15,
            ))
        } else {
            ci.without_framer_check()
        };
        self.jobs.iter().fold(ci, |ci, job| match job {
            CiJob::Plain(job) => ci.job(job.clone()),
            CiJob::Compiling(job) => ci.job(self.build(runner, job)),
        })
    }

    fn build(&self, runner: TaskRunner, job: &CompilingJob) -> Job {
        let mut built = Job::new(&job.id)
            .name(&job.name)
            .timeout_minutes(job.timeout_minutes);
        if job.matrix {
            built = built.runs_on_matrix();
        }
        built.steps_mut().extend(
            [checkout(), install_tools(), rust_cache_saved_on_main()]
                .into_iter()
                .chain(self.apt_packages.steps(CACHE))
                .chain(self.setup.iter().cloned())
                .chain(job.before.iter().cloned())
                .chain([Step::run(runner.command(&job.task))])
                .chain(job.after.iter().cloned()),
        );
        built
    }
}

/// A CI job that invokes the preset's task runner after checking out, installing tools,
/// restoring the build cache, installing the [`Ci::apt_packages`] and running
/// the [`Ci::setup`] steps.
#[derive(Clone, Debug)]
pub struct CompilingJob {
    id: String,
    name: String,
    task: String,
    timeout_minutes: u32,
    matrix: bool,
    before: Vec<Step>,
    after: Vec<Step>,
}

impl CompilingJob {
    /// A job on `ubuntu-latest` with a 20-minute timeout.
    pub fn new(id: &str, name: &str, task: &str) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            task: task.into(),
            timeout_minutes: 20,
            matrix: false,
            before: Vec::new(),
            after: Vec::new(),
        }
    }

    pub fn timeout_minutes(mut self, minutes: u32) -> Self {
        self.timeout_minutes = minutes;
        self
    }

    /// Runs the job on every runner in [`Ci::matrix`].
    pub fn runs_on_matrix(mut self) -> Self {
        self.matrix = true;
        self
    }

    /// A step to run after the setup steps and before the task, such as
    /// installing a tool only this job needs.
    pub fn before(mut self, step: Step) -> Self {
        self.before.push(step);
        self
    }

    /// A step to run after the task.
    pub fn step(mut self, step: Step) -> Self {
        self.after.push(step);
        self
    }
}

pub(crate) fn checkout() -> Step {
    Step::checkout().name("Checkout repository")
}

pub(crate) fn rust_cache() -> Step {
    Step::uses(RUST_CACHE).name("Cache Rust builds")
}

pub(crate) fn task_job(
    runner: TaskRunner,
    id: &str,
    name: &str,
    task: &str,
    timeout_minutes: u32,
) -> Job {
    Job::new(id)
        .name(name)
        .timeout_minutes(timeout_minutes)
        .step(checkout())
        .step(install_tools())
        .step(Step::run(runner.command(task)))
}

fn install_tools() -> Step {
    Step::uses(MISE).name("Install tools")
}

/// Pull requests reuse the cache from `main` but don't write their own.
fn rust_cache_saved_on_main() -> Step {
    rust_cache().with("save-if", "${{ github.ref == 'refs/heads/main' }}")
}
