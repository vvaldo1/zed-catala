# Catala for Zed

Adds [Catala](https://catala-lang.org) support to the [Zed](https://zed.dev) editor:

- **Syntax highlighting** for `.catala_en`, `.catala_fr` and `.catala_pl` files, using the
  official [tree-sitter-catala](https://github.com/CatalaLang/tree-sitter-catala) grammar.
- **Errors, hover tooltips and autocomplete** from the official Catala language server,
  `catala-lsp`.

## Recommended setup: Linux, macOS or WSL

1. Install the language server with opam:

```sh
   opam install catala-lsp
   eval $(opam env)
```

2. Install this extension in Zed.
3. Add a `clerk.toml` to your project folder (see below).

On Windows, install Catala inside WSL and open your project in Zed with
**Open Remote → WSL**. That's the setup the Catala docs recommend.

## Native Windows (works, with a few extra steps)

Catala can run directly on Windows through opam, but Zed may not find it.
If you see colors but no errors:

1. **Add opam's bin folder to your PATH.** Find it with `where.exe catala-lsp`
   (after loading `opam env`), then add that folder to your user PATH.
2. **Add the folder containing `libgmp-10.dll` to your PATH** if catala-lsp fails
   to start with a missing-DLL error. Find it with `where.exe libgmp-10.dll`.
3. **Or point Zed straight at catala-lsp** in `settings.json`, using forward slashes:

```json
   "lsp": {
     "catala-lsp": {
       "binary": { "path": "C:/path/to/catala-lsp.exe" }
     }
   }
```

Fully restart Zed after changing PATH.

## Required: a clerk.toml in your project

catala-lsp currently **skips files silently** in folders without a `clerk.toml`:
you get highlighting but no errors. Add this file to your project's root folder:

```toml
[project]
include_dirs = ["."]
```

Then reopen your Catala file. (Known issue in catala-lsp: https://github.com/CatalaLang/catala-language-server/issues/312)

## Optional: formatting

```sh
opam install catala-format
```

## License

MIT. The highlight queries are adapted from
[CatalaLang/tree-sitter-catala](https://github.com/CatalaLang/tree-sitter-catala)
(Apache-2.0).
