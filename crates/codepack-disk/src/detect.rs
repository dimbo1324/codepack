//! Which directories can be rebuilt. A name alone is never enough: each rule also needs
//! a file proving that the tool which recreates the directory is really in play, either
//! beside it (the parent's listing) or inside it (its own listing).

use std::ffi::OsStr;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Category {
    NodeModules,
    RustTarget,
    PythonVenv,
    PythonCache,
    BuildOutput,
    GradleCache,
    DotnetBuild,
    MavenTarget,
}

impl Category {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::NodeModules => "node_modules",
            Self::RustTarget => "rust_target",
            Self::PythonVenv => "python_venv",
            Self::PythonCache => "python_cache",
            Self::BuildOutput => "build_output",
            Self::GradleCache => "gradle_cache",
            Self::DotnetBuild => "dotnet_build",
            Self::MavenTarget => "maven_target",
        }
    }
}

const NODE_MODULES: &str = "node_modules";
const NODE_EVIDENCE: &[&str] = &["package.json"];
const NODE_LOCKFILES: &[&str] = &[
    "package-lock.json",
    "npm-shrinkwrap.json",
    "yarn.lock",
    "pnpm-lock.yaml",
    "bun.lock",
    "bun.lockb",
];
const CARGO_MANIFEST: &str = "Cargo.toml";
const MAVEN_MANIFEST: &str = "pom.xml";
const TARGET_DIR: &str = "target";
const BUILD_OUTPUT_DIRS: &[&str] = &["build", "dist"];
const PYTHON_MANIFESTS: &[&str] = &["pyproject.toml", "setup.py"];
const GRADLE_BUILD_FILES: &[&str] = &["build.gradle", "build.gradle.kts"];
const GRADLE_SETTINGS_FILES: &[&str] = &["settings.gradle", "settings.gradle.kts"];
const GRADLE_CACHE_DIR: &str = ".gradle";
const DOTNET_PROJECT_EXTENSIONS: &[&str] = &["csproj", "fsproj", "vbproj"];
const DOTNET_OUTPUT_DIRS: &[&str] = &["bin", "obj"];
const VENV_CONFIG: &str = "pyvenv.cfg";
const PYTHON_BYTECODE_EXTENSIONS: &[&str] = &["pyc", "pyo"];
const PYTHON_BYTECODE_DIR: &str = "__pycache__";
const PYTHON_TOOL_CACHES: &[&str] = &[".pytest_cache", ".mypy_cache", ".ruff_cache"];
const CACHE_DIR_TAG: &str = "CACHEDIR.TAG";

/// Windows file systems ignore case; elsewhere `Target` and `target` are two names.
fn name_is(name: &OsStr, expected: &str) -> bool {
    if cfg!(windows) {
        name.to_str()
            .is_some_and(|name| name.eq_ignore_ascii_case(expected))
    } else {
        name == OsStr::new(expected)
    }
}

fn name_is_any(name: &OsStr, expected: &[&str]) -> bool {
    expected.iter().any(|candidate| name_is(name, candidate))
}

fn has_extension(name: &OsStr, extensions: &[&str]) -> bool {
    Path::new(name)
        .extension()
        .and_then(OsStr::to_str)
        .is_some_and(|extension| {
            extensions
                .iter()
                .any(|candidate| extension.eq_ignore_ascii_case(candidate))
        })
}

/// A directory whose contents are installed packages. Nothing below one is classified:
/// every package ships its own manifest, which would make parts of a global tool
/// installation look rebuildable.
pub(crate) fn is_dependency_store(name: &OsStr) -> bool {
    name_is(name, NODE_MODULES)
}

/// The evidence found among one directory's own files.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Markers {
    node_manifest: bool,
    node_lockfile: bool,
    cargo_manifest: bool,
    maven_manifest: bool,
    python_manifest: bool,
    gradle_build: bool,
    gradle_settings: bool,
    dotnet_project: bool,
    venv_config: bool,
    python_bytecode: bool,
    cache_dir_tag: bool,
}

impl Markers {
    pub(crate) fn observe(&mut self, file_name: &OsStr) {
        self.node_manifest |= name_is_any(file_name, NODE_EVIDENCE);
        self.node_lockfile |= name_is_any(file_name, NODE_LOCKFILES);
        self.cargo_manifest |= name_is(file_name, CARGO_MANIFEST);
        self.maven_manifest |= name_is(file_name, MAVEN_MANIFEST);
        self.python_manifest |= name_is_any(file_name, PYTHON_MANIFESTS);
        self.gradle_build |= name_is_any(file_name, GRADLE_BUILD_FILES);
        self.gradle_settings |= name_is_any(file_name, GRADLE_SETTINGS_FILES);
        self.dotnet_project |= has_extension(file_name, DOTNET_PROJECT_EXTENSIONS);
        self.venv_config |= name_is(file_name, VENV_CONFIG);
        self.python_bytecode |= has_extension(file_name, PYTHON_BYTECODE_EXTENSIONS);
        self.cache_dir_tag |= name_is(file_name, CACHE_DIR_TAG);
    }

    /// The category of a subdirectory called `name`, judged by the files beside it.
    pub(crate) fn child_category(&self, name: &OsStr) -> Option<Category> {
        if name_is(name, NODE_MODULES) && (self.node_manifest || self.node_lockfile) {
            return Some(Category::NodeModules);
        }
        if name_is(name, TARGET_DIR) && self.cargo_manifest {
            return Some(Category::RustTarget);
        }
        if name_is(name, TARGET_DIR) && self.maven_manifest {
            return Some(Category::MavenTarget);
        }
        if name_is_any(name, BUILD_OUTPUT_DIRS)
            && (self.node_manifest || self.python_manifest || self.gradle_build)
        {
            return Some(Category::BuildOutput);
        }
        if name_is(name, GRADLE_CACHE_DIR) && (self.gradle_build || self.gradle_settings) {
            return Some(Category::GradleCache);
        }
        if name_is_any(name, DOTNET_OUTPUT_DIRS) && self.dotnet_project {
            return Some(Category::DotnetBuild);
        }
        None
    }

    /// The category of the directory these files are in, judged by the files themselves.
    pub(crate) fn own_category(&self, name: &OsStr) -> Option<Category> {
        if self.venv_config {
            return Some(Category::PythonVenv);
        }
        if (name_is(name, PYTHON_BYTECODE_DIR) && self.python_bytecode)
            || (name_is_any(name, PYTHON_TOOL_CACHES) && self.cache_dir_tag)
        {
            return Some(Category::PythonCache);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn markers(files: &[&str]) -> Markers {
        let mut markers = Markers::default();
        for file in files {
            markers.observe(OsStr::new(file));
        }
        markers
    }

    fn child(files: &[&str], name: &str) -> Option<&'static str> {
        markers(files)
            .child_category(OsStr::new(name))
            .map(Category::as_str)
    }

    #[test]
    fn a_name_without_evidence_is_never_reclaimable() {
        for name in [
            "node_modules",
            "target",
            "build",
            "dist",
            ".gradle",
            "bin",
            "obj",
        ] {
            assert_eq!(child(&[], name), None, "{name}");
            assert_eq!(child(&["README.md", "main.c"], name), None, "{name}");
        }
        for name in ["__pycache__", ".venv", "venv", ".pytest_cache"] {
            let own = markers(&["notes.txt"]).own_category(OsStr::new(name));
            assert_eq!(own, None, "{name}");
        }
    }

    #[test]
    fn target_needs_a_cargo_or_maven_manifest_and_nothing_else_will_do() {
        assert_eq!(child(&["Cargo.toml"], "target"), Some("rust_target"));
        assert_eq!(child(&["pom.xml"], "target"), Some("maven_target"));
        assert_eq!(child(&["package.json", "build.gradle"], "target"), None);
        assert_eq!(child(&["README.md"], "target"), None);
    }

    #[test]
    fn a_directory_with_both_manifests_is_read_as_cargo() {
        assert_eq!(
            child(&["pom.xml", "Cargo.toml"], "target"),
            Some("rust_target")
        );
    }

    #[test]
    fn build_and_dist_need_a_package_manifest() {
        for manifest in [
            "package.json",
            "pyproject.toml",
            "setup.py",
            "build.gradle",
            "build.gradle.kts",
        ] {
            for name in ["build", "dist"] {
                assert_eq!(
                    child(&[manifest], name),
                    Some("build_output"),
                    "{manifest}/{name}"
                );
            }
        }
        assert_eq!(child(&["Cargo.toml", "CMakeLists.txt"], "build"), None);
    }

    #[test]
    fn node_modules_needs_a_manifest_or_a_lockfile() {
        assert_eq!(
            child(&["package.json"], "node_modules"),
            Some("node_modules")
        );
        assert_eq!(
            child(&["pnpm-lock.yaml"], "node_modules"),
            Some("node_modules")
        );
        assert_eq!(child(&["Cargo.toml"], "node_modules"), None);
    }

    #[test]
    fn dotnet_and_gradle_rules_need_their_own_project_files() {
        assert_eq!(child(&["App.csproj"], "bin"), Some("dotnet_build"));
        assert_eq!(child(&["Lib.FSPROJ"], "obj"), Some("dotnet_build"));
        assert_eq!(child(&["App.sln"], "bin"), None);
        assert_eq!(child(&["settings.gradle"], ".gradle"), Some("gradle_cache"));
        assert_eq!(child(&["settings.gradle"], "build"), None);
    }

    #[test]
    fn a_virtual_environment_is_recognised_by_its_config_under_any_name() {
        let own = markers(&["pyvenv.cfg"]).own_category(OsStr::new("anything"));
        assert_eq!(own, Some(Category::PythonVenv));
    }

    #[test]
    fn python_caches_need_their_contents_to_match_their_name() {
        let bytecode = markers(&["mod.cpython-312.pyc"]);
        assert_eq!(
            bytecode.own_category(OsStr::new("__pycache__")),
            Some(Category::PythonCache)
        );
        assert_eq!(bytecode.own_category(OsStr::new("src")), None);
        let tagged = markers(&["CACHEDIR.TAG"]);
        assert_eq!(
            tagged.own_category(OsStr::new(".ruff_cache")),
            Some(Category::PythonCache)
        );
        assert_eq!(tagged.own_category(OsStr::new("downloads")), None);
    }

    #[test]
    fn name_case_follows_the_platform() {
        assert_eq!(child(&["cargo.toml"], "Target").is_some(), cfg!(windows));
    }
}
