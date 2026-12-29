//! FANAL — serveur dédié expérimental : sans fenêtre, sans rendu, sans audio.
//! Options et fonctionnement : `fanal-server --aide`, `docs/SERVEUR-DEDIE.md`.
//! Ce binaire reste une application console (pas de sous-système fenêtré sous Windows).
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(fanal::serveur::executer(&args));
}
