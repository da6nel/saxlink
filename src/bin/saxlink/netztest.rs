// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Prüft, ob die UDP-Ports 5198 und 5199 aus dem Internet erreichbar sind, und schaltet sonst den Proxy ein.

use echolink::config::{self, Config};
use echolink::rede::{self, Registo, Resultado};
use gtk::glib;

/// `--netztest`: bei der Installation, einmal je Rechner. Die Installation scheitert nie daran.
pub fn bei_installation() -> glib::ExitCode {
    let ziel = rede::ficheiro_instalacao();
    if rede::conclusivo_em(&ziel).is_none() {
        let r = Registo::agora(rede::testa());
        println!("SaxLink-Netztest: {}", r.resultado.descricao());
        let _ = rede::grava(&ziel, &r);
    }
    glib::ExitCode::SUCCESS
}

pub fn im_hintergrund() {
    if rede::ultimo().is_none() {
        std::thread::spawn(|| {
            let r = Registo::agora(rede::testa());
            if let Err(e) = rede::grava(&rede::ficheiro_utilizador(), &r) {
                echolink::log!("network test: not kept: {e:#}");
            }
        });
    }
}

/// Wendet ein neues Ergebnis genau einmal an. Gibt den Hinweis dazu zurück.
pub fn anwenden(cfg: &mut Config) -> Option<String> {
    let r = rede::ultimo().filter(|r| r.quando > cfg.rede_vista)?;
    cfg.rede_vista = r.quando;
    let proxy = matches!(r.resultado, Resultado::Bloqueado { .. }) && cfg.proxy.is_none();
    if proxy {
        cfg.proxy = Some("auto".into());
    }
    echolink::log!("network test: {}", r.resultado.descricao());
    if let Err(e) = config::actualiza(|c| {
        c.rede_vista = r.quando;
        if proxy {
            c.proxy = Some("auto".into());
        }
    }) {
        echolink::log!("network test: the settings were not saved: {e:#}");
    }
    proxy.then(|| "Die Ports 5198 und 5199 sind von außen nicht erreichbar. SaxLink nutzt deshalb automatisch einen Proxy.".to_string())
}
