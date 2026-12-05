# Catala for Zed

Adds Catala support to the Zed editor:

- Syntax highlighting for `.catala_en`, `.catala_fr` and `.catala_pl` files, using the
  official CatalaLang Tree-sitter grammar.
- Errors, hover tooltips and autocomplete from the official Catala language server, `catala-lsp`.

## Requirements

- `catala-lsp`, installed with `opam install catala-lsp`.
- Zed must be able to find it. Either add opam's bin folder to your PATH, or set the path in
  Zed's settings.json:

  ```json
  "lsp": { "catala-lsp": { "binary": { "path": "C:\\path\\to\\catala-lsp.exe" } } }
  ```

- Your project folder needs a `clerk.toml` file. Without one, catala-lsp ignores every file
  and shows no errors. A minimal one is enough:

  ```toml
  [project]
  include_dirs = ["."]
  ```

  (Without `clerk.toml`, catala-lsp's default include dir stays the relative `.`. It is then
  compared with the file's absolute folder, the two never match, and the file is skipped
  with only a debug-level log line.)

- Optional: install `catala-format` for code formatting (see the catala-language-server README).

## License

Apache-2.0. Highlight queries adapted from CatalaLang/tree-sitter-catala (Apache-2.0).
