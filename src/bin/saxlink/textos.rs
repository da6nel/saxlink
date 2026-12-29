// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Die deutschen Texte der übernommenen Teile (CQ-Ruf, Funkrunden, Karte) und der Meldungen aus dem Netzwerkteil.

use echolink::msg::Msg;

const TEXTE: &[(&str, &str)] = &[
    ("b_connect", "VERBINDEN"),
    ("s_cancel", "ABBRECHEN"),
    ("s_save", "SICHERN"),
    ("n_rep", "Relais"),
    ("n_link", "Links"),
    ("n_user", "Einzelstationen"),
    ("m_audio", "Ton: {detail}"),
    ("m_audio_error", "Kein Ton ({detail}). Prüfe Mikrofon und Lautsprecher und starte SaxLink neu. Liste und Nachrichten funktionieren."),
    ("m_calling", "Rufe {label} …"),
    ("m_chat_not_sent", "Nicht verbunden. Die Nachricht wurde nicht gesendet."),
    ("m_disc_quit", "Getrennt, SaxLink wird beendet."),
    ("m_disc_switching", "Getrennt, die Station wird gewechselt."),
    ("m_disc_user", "Getrennt."),
    ("m_peer_disc", "Die Gegenstation hat die Verbindung beendet."),
    ("m_incoming", "{callsign} ruft dich an."),
    ("m_refused", "Anruf von {callsign} abgelehnt, weil du besetzt bist oder keine Anrufe annimmst."),
    ("m_denied", "Anruf von {callsign} abgelehnt, die Station steht auf deiner Sperrliste."),
    ("m_connected", "Verbunden mit {callsign}."),
    ("m_tx_limit", "Drei Minuten sind um, die Sendung wurde beendet."),
    ("m_no_answer", "{label} antwortet nicht. Die Station ist vielleicht aus oder besetzt. Versuche es in einer Minute noch einmal."),
    ("m_declined", "{label} hat abgelehnt. Die Station ist vielleicht besetzt oder nimmt keine Einzelstationen an. Versuche es in einer Minute noch einmal."),
    ("m_ports_changed", "Dein Router ändert die Ports (UDP {port} statt 5199). Antwortet eine Station nicht, wähle in den Einstellungen unter Verbindung den automatischen Proxy."),
    ("m_lost", "Der Kontakt zu {callsign} ist abgerissen."),
    ("m_stations", "{n} Stationen geladen."),
    ("m_dir_error", "Das EchoLink-Verzeichnis ist nicht erreichbar: {detail}"),
    ("m_login_refused", "EchoLink hat die Anmeldung abgelehnt ({detail}). Prüfe Rufzeichen und Passwort. Dein Rufzeichen muss auf echolink.org freigeschaltet sein."),
    ("m_stub", "Das Verzeichnis hat nur {n} Stationen geschickt. Das passiert, wenn die Anmeldung nicht gültig ist. Prüfe Rufzeichen und Passwort."),
    ("m_stub_culprit", "Das Verzeichnis hat nur {n} Stationen geschickt. Unter deiner Adresse {ip} ist auch {callsign} angemeldet und nicht freigeschaltet. Beende EchoLink auf dem anderen Gerät."),
    ("m_proxy_lost", "Der Proxy ist weg, ich verbinde neu …"),
    ("m_connect_first", "Verbinde dich zuerst mit einer Station."),
    ("m_no_address", "{callsign} ist gerade nicht im Verzeichnis."),
    ("m_node_offline", "Node {node} ist gerade nicht online."),
    ("m_refreshing", "Die Stationsliste wird neu geladen …"),
    ("m_fav_not_saved", "Die Favoriten ließen sich nicht speichern: {detail}"),
    ("map_tip", "{flag} {country}: {n} Stationen"),
    ("map_zoom_in", "Vergrößern"),
    ("map_zoom_out", "Verkleinern"),
    ("map_zoom_all", "Ganze Karte"),
    ("d_0", "Mo"),
    ("d_1", "Di"),
    ("d_2", "Mi"),
    ("d_3", "Do"),
    ("d_4", "Fr"),
    ("d_5", "Sa"),
    ("d_6", "So"),
    ("ag_title", "FUNKRUNDEN"),
    ("ag_new", "NEUE RUNDE"),
    ("ag_edit", "Runde bearbeiten"),
    ("ag_delete", "LÖSCHEN"),
    ("ag_delete_q", "Die Runde „{name}“ löschen?"),
    ("ag_note", "SaxLink erinnert dich vorher und zum Beginn. Alle Zeiten sind UTC."),
    ("ag_empty", "Noch keine Runden. Mit NEUE RUNDE legst du die erste an."),
    ("ag_row", "{target} · {days} · {hhmm} UTC · {notice}"),
    ("ag_notice_min", "Erinnerung {min} min vorher"),
    ("ag_notice_none", "Erinnerung nur zum Beginn"),
    ("ag_next", "Nächstes Mal: {when}"),
    ("ag_no_days", "Kein Tag gewählt"),
    ("ag_every_day", "jeden Tag"),
    ("ag_name", "Name"),
    ("ag_name_ph", "Zum Beispiel: Sachsenrunde"),
    ("ag_target", "Node oder Rufzeichen"),
    ("ag_target_ph", "9999, DB0ABC-R oder *KONFERENZ*"),
    ("ag_days", "Tage"),
    ("ag_time", "Uhrzeit (UTC)"),
    ("ag_notice", "Erinnerung (Minuten vorher)"),
    ("ag_v_name", "Gib der Runde einen Namen."),
    ("ag_v_target", "Trage Node oder Rufzeichen ein."),
    ("ag_v_days", "Wähle mindestens einen Tag."),
    ("ag_v_time", "Trage die Uhrzeit in UTC ein, 00:00 bis 23:59."),
    ("cq_title", "CQ rufen"),
    ("cq_intro", "EchoLink bringt zwei Stationen zusammen, die gerade CQ rufen und zueinander passen. Findet sich jemand, verbindet SaxLink dich automatisch. Rufzeichen und Passwort gehen dafür verschlüsselt an echolink.org."),
    ("cq_languages", "SPRACHEN"),
    ("cq_types", "STATIONEN"),
    ("cq_countries", "LÄNDER"),
    ("cq_any", "Alle Länder"),
    ("cq_search_country", "Land suchen"),
    ("cq_refuse", "NICHT VERBINDEN MIT"),
    ("cq_last", "Anzahl der letzten Kontakte"),
    ("cq_refuse_hint", "Rufzeichen auf deiner Sperrliste bleiben ebenfalls außen vor."),
    ("cq_start", "CQ RUFEN"),
    ("cq_need_language", "Wähle mindestens eine Sprache."),
    ("cq_need_type", "Wähle mindestens eine Art von Station."),
];

/// Der Text zu einem Schlüssel; fehlt er, erscheint der Schlüssel selbst, damit der Fehler auffällt.
pub fn t(key: &str) -> &'static str {
    match TEXTE.iter().find(|(k, _)| *k == key) {
        Some((_, v)) => v,
        None => Box::leak(key.to_string().into_boxed_str()),
    }
}

pub fn tf(key: &str, valores: &[(&str, &str)]) -> String {
    let mut s = t(key).to_string();
    for (k, v) in valores {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

pub fn msg(m: &Msg) -> String {
    m.fill(t(m.key()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Jeder Schlüssel, den das Programm benutzt, hat einen Text.
    #[test]
    fn alle_schluessel_haben_texte() {
        let quellen = [include_str!("chamada_cq.rs"), include_str!("agenda.rs"), include_str!("mapa.rs"), include_str!("../../msg.rs")].concat();
        let mut n = 0;
        for teil in quellen.split('"').skip(1).step_by(1) {
            let praefix = ["m_", "ag_", "cq_", "map_", "d_"].iter().any(|p| teil.starts_with(p));
            if praefix && teil.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
                assert!(TEXTE.iter().any(|(k, _)| *k == teil), "{teil} fehlt");
                n += 1;
            }
        }
        assert!(n > 50);
        let m = Msg::Connected { callsign: "DB0ABC-R".into() };
        assert_eq!(msg(&m), "Verbunden mit DB0ABC-R.");
    }
}
