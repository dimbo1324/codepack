// Prettier owns everything rustfmt does not: the React frontend, and the repository's
// own configuration files. `cargo xtask fmt` runs both, and `.githooks/pre-commit` runs
// them over staged files.
//
// `printWidth: 100` mirrors `max_width = 100` in `rustfmt.toml`, so the whole repository
// wraps at one column. Everything else is Prettier's default on purpose.
//
// Markdown is deliberately **not** formatted; see `.prettierignore` for why.
/** @type {import("prettier").Config} */
export default {
  printWidth: 100,
};
