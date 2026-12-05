use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result};

struct CatalaExtension;

/// catala-lsp calls other Catala tools (like `clerk`) that live next to it in opam's
/// bin folder. Put that folder first on PATH so they are found even when Zed was not
/// started from a terminal where `opam env` was loaded.
fn env_with_dir_on_path(worktree: &zed::Worktree, binary: &str) -> Vec<(String, String)> {
    let (os, _) = zed::current_platform();
    let windows = matches!(os, zed::Os::Windows);
    let sep = if windows { ';' } else { ':' };

    let dir = binary
        .rfind(|c| c == '/' || c == '\\')
        .map(|i| binary[..i].to_string());

    let mut env = worktree.shell_env();
    let Some(dir) = dir else { return env };

    match env.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case("PATH")) {
        Some((_, v)) => *v = format!("{dir}{sep}{v}"),
        None => env.push(("PATH".to_string(), dir)),
    }
    env
}

impl zed::Extension for CatalaExtension {
    fn new() -> Self {
        CatalaExtension
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        // 1. A path set in Zed's settings.json wins:
        //    "lsp": { "catala-lsp": { "binary": { "path": "C:/.../catala-lsp.exe" } } }
        let binary = LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .ok()
            .and_then(|s| s.binary);
        if let Some(path) = binary.as_ref().and_then(|b| b.path.clone()) {
            return Ok(zed::Command {
                env: env_with_dir_on_path(worktree, &path),
                args: binary.and_then(|b| b.arguments).unwrap_or_default(),
                command: path,
            });
        }

        // 2. Otherwise look for catala-lsp on PATH (installed with `opam install catala-lsp`).
        let path = worktree.which("catala-lsp").ok_or_else(|| {
            "catala-lsp was not found. Install it with `opam install catala-lsp`, then either \
             add opam's bin folder to your PATH or set lsp.catala-lsp.binary.path in Zed settings."
                .to_string()
        })?;
        Ok(zed::Command {
            env: env_with_dir_on_path(worktree, &path),
            args: vec![],
            command: path,
        })
    }
}

zed::register_extension!(CatalaExtension);
