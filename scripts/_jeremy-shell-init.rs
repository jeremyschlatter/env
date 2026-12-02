use std::{vec, vec::Vec};
use anyhow::Result;

fn main() -> Result<()> {
    let (shell, fmts) = match std::env::args().nth(1).as_deref() {
        Some("bash") => ("bash", (
            "ghostty.bash",
            "export {k}=\"{v}\"",
            "alias {k}=\"{v}\"",
            "{k}() { eval \"$({v} $1)\" ; }",
            "eval \"$({k} bash)\"",
        )),
        Some("zsh") => ("zsh", (
            "ghostty-integration",
            "export {k}=\"{v}\"",
            "alias {k}=\"{v}\"",
            "{k}() { eval \"$({v} $1)\" ; }",
            "eval \"$({k} zsh)\"",
        )),
        Some("fish") => ("fish", (
            "vendor_conf.d/ghostty-shell-integration.fish",
            "set -gx {k} \"{v}\"",
            "abbr --add {k} \"{v}\"",
            "function {k}; {v} $argv | source; end",
            "{k} fish | source",
        )),
        _ => anyhow::bail!("usage: _jeremy-shell-init <bash|zsh|fish>"),
    };
    fn fmt(f: &str, k: &str, v: &str) {
        println!("{}", f.replace("{k}", k).replace("{v}", v));
    }
    if std::env::var("GHOSTTY_RESOURCES_DIR").is_ok() {
        println!("source $GHOSTTY_RESOURCES_DIR/shell-integration/{}/{}", shell, fmts.0);
    }
    for (k, v) in env(shell).iter() {
        fmt(fmts.1, k, v);
    }
    {
        // Move my entries to the front of PATH and drop duplicates. Plain prepending
        // would repeat them in every nested shell, and repeat the nix profile that
        // the nix installer's own shell hook already added.
        let home = std::env::var("HOME")?;
        let mut path = vec![
            // opcli shell plugin shims (symlinks to opcli named for the CLIs they
            // authenticate). Must come before the real executables.
            format!("{home}/.opcli/shims"),
            format!("{home}/go/bin"),
            format!("{home}/.nix-profile/bin"),
            format!("{home}/.npm-global/bin"),
            // nix itself. The nix installer's shell hook adds this too, but Determinate
            // Nix hooks only bash and zsh, not fish.
            "/nix/var/nix/profiles/default/bin".to_string(),
            // claude's native installer puts it here.
            format!("{home}/.local/bin"),
        ];
        for p in std::env::var("PATH")?.split(':') {
            if !path.iter().any(|q| q == p) {
                path.push(p.to_string());
            }
        }
        fmt(fmts.1, "PATH", &path.join(":"));
    }
    for (k, v) in aliases().iter() {
        fmt(fmts.2, k, v);
    }
    // Codex runs hooks in a daemon shared by every terminal unless told not to, and
    // ~/.codex/rex-resume-hook.sh needs to know which terminal it's in. There is no
    // config option for this. A real alias rather than an abbr, so that it also
    // applies to commands recalled from history. In fish, this makes a function.
    println!("alias codex='codex --no-daemon'");
    for (k, v) in eval_wraps().iter() {
        fmt(fmts.3, k, v);
    }
    for k in hooks().iter() {
        fmt(fmts.4, k, "");
    }
    Ok(())
}

fn hooks() -> Vec<&'static str> {
    vec![
        "direnv hook",
        "starship init",
        "atuin init",
        "zoxide init",
    ]
}

fn eval_wraps() -> Vec<(&'static str, &'static str)> {
    vec![
        ("clone", "_gitx github"),
        ("gitlab", "_gitx gitlab"),
    ]
}

fn aliases() -> Vec<(&'static str, &'static str)> {
    vec![
        ("k", "kubectl"),
        ("kg", "kubectl get"),
        ("kgp", "kubectl get pods"),

        ("e",   "exa"),
        ("ea",  "exa --all"),
        ("ee",  "exa --long --header --git"),
        ("ert", "exa --long --sort time"),
        ("et",  "exa --tree"),

        ("g", "git"),
        ("gst", "git status"),
        ("gdiff", "git diff"),
        ("gadd", "git add"),

        ("cd", "z"),

        ("cd..", "cd .."),
        ("cat",  "bat"),
        ("vit",  "vi -c ':vsplit term://shell'"),
        ("d",    "docker"),

        ("light", "_colorscheme light"),
        ("dark",  "_colorscheme dark"),

        ("ff", "vi $HOME/nix/public-base/flake.nix"),
        ("f", "vi $HOME/nix/public-base/flake.nix && i"),
        ("u", "I_DOT_PY_DO_FULL_UPDATE=1 i"),

        ("gemma", "llm -m gemma3:12b"),

        ("zw", "z $(work)"),
        ("zc", "z $HOME/claude"),

        ("r", "opcli run"),
        ("rt", "opcli run --tui"),

        ("w", "claude --worktree"),
        ("ws", "git worktree list"),
    ]
}

fn env(shell: &'static str) -> Vec<(&'static str, &'static str)> {
    // NOTE: The values here get interpreted by the shell before getting put in the environment.
    // This may or may not be what I want?
    vec![
        ("NIX_PROFILE", "$HOME/.nix-profile"),

        // Use vim for editing.
        ("EDITOR", "vim"),

        // Make git diff, and anything else that pipes through less,
        // display utf-8 characters properly.
        // Credit to http://stackoverflow.com/a/19436421
        ("LESSCHARSET", "UTF-8"),

        ("XDG_DATA_DIRS", "$NIX_PROFILE/share"),

        // https://stackoverflow.com/a/37578829
        ("XDG_DATA_DIRS", "$XDG_DATA_DIRS:/usr/share/ubuntu:/usr/share/gnome:/usr/local/share/:/usr/share/"),

        // Don't log starship warnings.
        // (Most common warning: git command timed out in large git directory).
        ("STARSHIP_LOG", "error"),

        // ghostty (and most other terminals) set this by default,
        // but it doesn't get propagated through ssh sessions.
        // So we'll set it again just in case we're running in an ssh session.
        ("COLORTERM", "truecolor"),

        // npm defaults to ~/.npmrc for user config. Need this to get my checked-in config.
        ("NPM_CONFIG_USERCONFIG", "$HOME/.config/npmrc"),

        ("UV_CONFIG_FILE", "$HOME/.nix-profile/config/uv/uv.toml"),

        // with SHELL=fish, nix remote building says
        //   `Couldn't execute fish -c "echo started": No such file or directory`
        // with SHELL= , nix remote building works but nix shell says
        //   `unable to execute '': No such file or directory`
        ("SHELL", shell),

        // macOS's /usr/bin/curl (and anything else on Apple's LibreSSL) trusts
        // /etc/ssl/cert.pem, which is SIP-protected and only updated with OS releases.
        // Point it at the nix CA bundle instead, which I can update immediately.
        // Prompted by eMudhra's weak-key CA incident (Oct 2026): Apple's cert.pem still
        // trusted emSign ECC Root CA - G3 after Mozilla dropped it.
        // Must be the no-trust-rules variant: ca-bundle.crt includes email-only roots
        // (eg Comodo AAA, which cross-signed the bad eMudhra intermediates) as
        // "TRUSTED CERTIFICATE" entries, and LibreSSL ignores those rules and trusts
        // them for TLS. Test (both should fail):
        //   curl https://dv-g3b-emudhra.we-have-a-problem.com/
        //   curl https://dv-g3b-aaa-emudhra.we-have-a-problem.com/
        ("SSL_CERT_FILE", "/nix/var/nix/profiles/default/etc/ssl/certs/ca-no-trust-rules-bundle.crt"),

        // timg only autodetects kitty graphics support for a hardcoded list of
        // terminals, which does not include rex. Without this it falls back to
        // blurry quarter-block rendering.
        ("TIMG_PIXELATION", "kitty"),

        ("OPCLI_AUTO_ACCOUNT", "1"),
        ("OPCLI_AUTO_BACKUP_1PASSWORD_DB", "1"),
        ("OPCLI_RUN_SUBSTITUTE_ARGS", "1"),
    ]
}
