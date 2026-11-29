/// One tool the report asks about. Everything passed to a process comes from this table.
#[derive(Debug)]
pub(super) struct ToolSpec {
    pub(super) id: &'static str,
    pub(super) name: &'static str,
    /// Names looked up on `PATH`, in order of preference.
    pub(super) executables: &'static [&'static str],
    pub(super) arguments: &'static [&'static str],
    /// Text the version follows, for tools that print another version first.
    pub(super) version_marker: Option<&'static str>,
    /// The tool has no version switch: it prints a banner with its usage text and may
    /// report that as a failure.
    pub(super) usage_exits_nonzero: bool,
}

const fn tool(
    id: &'static str,
    name: &'static str,
    executables: &'static [&'static str],
    arguments: &'static [&'static str],
) -> ToolSpec {
    ToolSpec {
        id,
        name,
        executables,
        arguments,
        version_marker: None,
        usage_exits_nonzero: false,
    }
}

const fn banner(
    id: &'static str,
    name: &'static str,
    executables: &'static [&'static str],
) -> ToolSpec {
    ToolSpec {
        usage_exits_nonzero: true,
        ..tool(id, name, executables, &[])
    }
}

const VERSION: &[&str] = &["--version"];

/// Unix systems keep the unversioned name for Python 2 or leave it out.
const PYTHON: &[&str] = if cfg!(windows) {
    &["python"]
} else {
    &["python3", "python"]
};
const PIP: &[&str] = if cfg!(windows) {
    &["pip"]
} else {
    &["pip3", "pip"]
};

pub(super) const TOOLS: &[ToolSpec] = &[
    tool("git", "Git", &["git"], VERSION),
    tool("rustc", "Rust compiler", &["rustc"], VERSION),
    tool("cargo", "Cargo", &["cargo"], VERSION),
    tool("node", "Node.js", &["node"], VERSION),
    tool("npm", "npm", &["npm"], VERSION),
    tool("pnpm", "pnpm", &["pnpm"], VERSION),
    tool("yarn", "Yarn", &["yarn"], VERSION),
    tool("bun", "Bun", &["bun"], VERSION),
    tool("deno", "Deno", &["deno"], VERSION),
    tool("python", "Python", PYTHON, VERSION),
    tool("pip", "pip", PIP, VERSION),
    tool("go", "Go", &["go"], &["version"]),
    tool("java", "Java", &["java"], &["-version"]),
    tool("javac", "Java compiler", &["javac"], &["-version"]),
    tool("dotnet", ".NET SDK", &["dotnet"], VERSION),
    tool("gcc", "GCC", &["gcc"], VERSION),
    tool("clang", "Clang", &["clang"], VERSION),
    tool("cmake", "CMake", &["cmake"], VERSION),
    tool("make", "Make", &["make"], VERSION),
    tool("docker", "Docker", &["docker"], VERSION),
    tool("kubectl", "kubectl", &["kubectl"], &["version", "--client"]),
    tool("php", "PHP", &["php"], VERSION),
    tool("ruby", "Ruby", &["ruby"], VERSION),
    ToolSpec {
        version_marker: Some("Swift version "),
        ..tool("swift", "Swift", &["swift"], VERSION)
    },
    tool("gh", "GitHub CLI", &["gh"], VERSION),
    banner("rar", "RAR", &["rar"]),
    banner("7z", "7-Zip", &["7z"]),
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn the_table_lists_each_agreed_tool_once() {
        let ids: Vec<&str> = TOOLS.iter().map(|spec| spec.id).collect();

        assert_eq!(
            ids,
            [
                "git", "rustc", "cargo", "node", "npm", "pnpm", "yarn", "bun", "deno", "python",
                "pip", "go", "java", "javac", "dotnet", "gcc", "clang", "cmake", "make", "docker",
                "kubectl", "php", "ruby", "swift", "gh", "rar", "7z",
            ]
        );
        assert_eq!(ids.iter().collect::<HashSet<_>>().len(), ids.len());
    }

    #[test]
    fn arguments_are_inert_even_for_a_batch_file() {
        for spec in TOOLS {
            for argument in spec.arguments {
                assert!(
                    argument
                        .chars()
                        .all(|c| c.is_ascii_alphabetic() || c == '-'),
                    "{}: {argument}",
                    spec.id
                );
            }
        }
    }
}
