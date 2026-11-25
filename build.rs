//! Fail early, with the fix in the message, when RUSTC_BOOTSTRAP does not allow
//! arc-swap's `thread_local` language feature. Without it the build still fails,
//! but only as E0554 inside arc-swap, which does not say what to do.
fn main() {
    println!("cargo:rerun-if-env-changed=RUSTC_BOOTSTRAP");
    let allowed = std::env::var("RUSTC_BOOTSTRAP").is_ok_and(|value| {
        value == "1" || value.split(',').any(|krate| krate.trim() == "arc_swap")
    });
    if !allowed {
        panic!(
            "\n\nworktable needs RUSTC_BOOTSTRAP to include arc_swap.\n\
             \n\
             The page list snapshot uses arc-swap's experimental-thread-local feature, which\n\
             needs the thread_local language feature. Cargo does not let a dependency enable it,\n\
             so the workspace that builds worktable has to. Add this to that workspace's\n\
             .cargo/config.toml:\n\
             \n\
             [env]\n\
             RUSTC_BOOTSTRAP = \"arc_swap\"\n\
             \n\
             It allows unstable features in the arc_swap crate only. See README.md, \"Install\".\n\n"
        );
    }
}
