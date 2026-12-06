//! État de la machine : réseau, batterie, son, alimentation.
//! Tout est lu dans les fichiers du noyau (/sys, /proc) ou via des outils
//! standards (wpctl pour le son, systemctl pour l'alimentation).

use std::fs;
use std::process::Command;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Reseau {
    /// Wi-Fi connecté, qualité du signal en %.
    Wifi(u8),
    /// Câble réseau branché.
    Filaire,
    /// Aucune connexion.
    Aucun,
}

/// Wi-Fi allumé ? (None : pas de gestionnaire de réseau)
pub fn wifi_actif() -> Option<bool> {
    let sortie = std::process::Command::new("nmcli").args(["radio", "wifi"]).env("LC_ALL", "C.UTF-8").output().ok()?;
    if !sortie.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&sortie.stdout).trim() == "enabled")
}

/// Allume ou éteint le Wi-Fi
pub fn allumer_wifi(oui: bool) {
    let _ = std::process::Command::new("nmcli").args(["radio", "wifi", if oui { "on" } else { "off" }]).status();
}

pub fn reseau() -> Reseau {
    // Wi-Fi : /proc/net/wireless liste les cartes et la qualité du lien.
    if let Ok(contenu) = fs::read_to_string("/proc/net/wireless") {
        for ligne in contenu.lines().skip(2) {
            let champs: Vec<&str> = ligne.split_whitespace().collect();
            if champs.len() > 2 {
                let lien: f32 = champs[2].trim_end_matches('.').parse().unwrap_or(0.0);
                let carte = champs[0].trim_end_matches(':');
                if lien > 0.0 && etat_carte(carte) == "up" {
                    return Reseau::Wifi(((lien / 70.0) * 100.0).clamp(0.0, 100.0) as u8);
                }
            }
        }
    }
    // Câble : une carte non Wi-Fi active.
    if let Ok(cartes) = fs::read_dir("/sys/class/net") {
        for carte in cartes.flatten() {
            let nom = carte.file_name().to_string_lossy().to_string();
            if nom == "lo" || carte.path().join("wireless").exists() {
                continue;
            }
            let virtuelle = fs::read_link(carte.path())
                .map(|c| c.to_string_lossy().contains("/virtual/"))
                .unwrap_or(false);
            if !virtuelle && etat_carte(&nom) == "up" {
                return Reseau::Filaire;
            }
        }
    }
    Reseau::Aucun
}

fn etat_carte(nom: &str) -> String {
    fs::read_to_string(format!("/sys/class/net/{nom}/operstate"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// Niveau de batterie en % et « en charge », ou None sur un PC fixe.
pub fn batterie() -> Option<(u8, bool)> {
    // Bancs d'essai : batterie simulée (SOLEOS_TEST_BATTERIE=71)
    if let Some(n) = std::env::var("SOLEOS_TEST_BATTERIE").ok().and_then(|v| v.parse::<u8>().ok()) {
        return Some((n.min(100), std::env::var_os("SOLEOS_TEST_SECTEUR").is_some()));
    }
    // Chargeur branché (v1.0.1) : aussi quand la batterie est pleine ou que le PC limite la
    // charge (« Not charging »), et d'après le chargeur lui-même (secteur, USB-C)
    batterie_dans(std::path::Path::new("/sys/class/power_supply"))
}

fn batterie_dans(dossier: &std::path::Path) -> Option<(u8, bool)> {
    let mut secteur = false;
    let mut batterie = None;
    for source in fs::read_dir(dossier).ok()?.flatten() {
        let p = source.path();
        let type_ = fs::read_to_string(p.join("type")).unwrap_or_default();
        match type_.trim() {
            "Mains" | "USB" => {
                if fs::read_to_string(p.join("online")).map(|o| o.trim() == "1").unwrap_or(false) {
                    secteur = true;
                }
            }
            "Battery" if batterie.is_none() => {
                // (batterie de souris ou de casque Bluetooth : « scope = Device », ignorée)
                if fs::read_to_string(p.join("scope")).map(|s| s.trim() == "Device").unwrap_or(false) {
                    continue;
                }
                let Some(niveau) = fs::read_to_string(p.join("capacity")).ok().and_then(|c| c.trim().parse::<u8>().ok()) else { continue };
                let statut = fs::read_to_string(p.join("status")).unwrap_or_default();
                batterie = Some((niveau.min(100), matches!(statut.trim(), "Charging" | "Full" | "Not charging")));
            }
            _ => {}
        }
    }
    batterie.map(|(n, c)| (n, c || secteur))
}

/// Volume (0 à 100) et « coupé », ou None si le son n'est pas disponible.
pub fn volume() -> Option<(u8, bool)> {
    let sortie = Command::new("wpctl").args(["get-volume", "@DEFAULT_AUDIO_SINK@"]).env("LC_ALL", "C.UTF-8").output().ok()?;
    if !sortie.status.success() {
        return None;
    }
    // Exemple : « Volume: 0.40 [MUTED] »
    let texte = String::from_utf8_lossy(&sortie.stdout);
    let valeur: f32 = texte.split_whitespace().nth(1)?.parse().ok()?;
    Some(((valeur * 100.0).round().clamp(0.0, 150.0) as u8, texte.contains("MUTED")))
}

pub fn regler_volume(pourcent: u8) {
    let _ = Command::new("wpctl")
        .args(["set-volume", "-l", "1.0", "@DEFAULT_AUDIO_SINK@", &format!("{pourcent}%")])
        .status();
}

pub fn couper_son(couper: bool) {
    let _ = Command::new("wpctl")
        .args(["set-mute", "@DEFAULT_AUDIO_SINK@", if couper { "1" } else { "0" }])
        .status();
}

/// Batterie présente : chargeur branché ? (None sur un PC fixe)
pub fn secteur() -> Option<bool> {
    let mut batterie = false;
    let mut branche = false;
    for source in fs::read_dir("/sys/class/power_supply").ok()?.flatten() {
        let p = source.path();
        let type_ = fs::read_to_string(p.join("type")).unwrap_or_default();
        match type_.trim() {
            "Battery" => {
                if fs::read_to_string(p.join("scope")).map(|s| s.trim() != "Device").unwrap_or(true) {
                    batterie = true;
                }
            }
            "Mains" | "USB" | "USB_C" | "USB_PD" => {
                if fs::read_to_string(p.join("online")).map(|s| s.trim() == "1").unwrap_or(false) {
                    branche = true;
                }
            }
            _ => {}
        }
    }
    batterie.then_some(branche)
}

fn lire_nombre(p: &std::path::Path, nom: &str) -> Option<f64> {
    fs::read_to_string(p.join(nom)).ok()?.trim().parse().ok()
}

/// Autonomie restante, telle qu'on peut l'afficher honnêtement
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Autonomie {
    /// Sur secteur, ou batterie pleine
    Aucune,
    /// Sur batterie, mais pas encore assez de mesures (moins de 2 minutes)
    Calcul,
    /// Heures restantes (moyenne des 10 dernières minutes, avec marge de prudence)
    Heures(f64),
}

/// Fenêtre de la moyenne et minimum de recul avant d'annoncer une autonomie
const FENETRE_CONSO: u64 = 600;
const RECUL_MIN_CONSO: u64 = 110;
/// Beaucoup de batteries se surestiment (Chuwi : 60 Wh annoncés pour 55 Wh réels)
const MARGE_BATTERIE: f64 = 0.9;

fn historique_conso() -> Option<std::path::PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").map(|d| std::path::PathBuf::from(d).join("soleos-consommation"))
}

/// Mesure instantanée : (watts, en décharge, énergie restante en Wh)
fn mesure_dans(dossier: &std::path::Path) -> Option<(f64, bool, Option<f64>)> {
    for source in fs::read_dir(dossier).ok()?.flatten() {
        let p = source.path();
        if fs::read_to_string(p.join("type")).unwrap_or_default().trim() != "Battery" {
            continue;
        }
        if fs::read_to_string(p.join("scope")).map(|s| s.trim() == "Device").unwrap_or(false) {
            continue;
        }
        let tension = lire_nombre(&p, "voltage_now").map(|v| v / 1e6);
        // power_now (µW), sinon courant (µA) × tension (µV)
        let watts = lire_nombre(&p, "power_now")
            .map(|w| w / 1e6)
            .or_else(|| Some(lire_nombre(&p, "current_now")? / 1e6 * tension?))?;
        let decharge = fs::read_to_string(p.join("status")).map(|s| s.trim() == "Discharging").unwrap_or(false);
        // Énergie restante : energy_now (µWh), sinon charge_now (µAh) × tension NOMINALE
        // (la tension du moment est plus haute que la nominale : elle gonflait la réserve)
        let nominale = lire_nombre(&p, "voltage_min_design").map(|v| v / 1e6).filter(|v| *v > 1.0).or(tension);
        let energie = lire_nombre(&p, "energy_now")
            .map(|e| e / 1e6)
            .or_else(|| Some(lire_nombre(&p, "charge_now")? / 1e6 * nominale?))
            .map(|e| e * MARGE_BATTERIE);
        return Some((watts.max(0.0), decharge, energie));
    }
    None
}

fn maintenant_s() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Mesures gardées « instant watts », celles des 10 dernières minutes seulement
fn lire_historique(fichier: &std::path::Path, maintenant: u64) -> Vec<(u64, f64)> {
    fs::read_to_string(fichier)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let (t, w) = l.split_once(' ')?;
            Some((t.parse().ok()?, w.parse().ok()?))
        })
        .filter(|(t, _)| *t <= maintenant && maintenant - *t <= FENETRE_CONSO)
        .collect()
}

/// Appelée toutes les 30 secondes par le bureau : garde la consommation des 10 dernières minutes
/// (fichier en mémoire, effacé dès que le chargeur est branché)
pub fn noter_consommation() {
    let Some(f) = historique_conso() else { return };
    noter_consommation_dans(std::path::Path::new("/sys/class/power_supply"), &f, maintenant_s());
}

fn noter_consommation_dans(sys: &std::path::Path, fichier: &std::path::Path, maintenant: u64) {
    match mesure_dans(sys) {
        Some((w, true, _)) if w > 0.05 => {
            let mut h = lire_historique(fichier, maintenant);
            h.push((maintenant, w));
            let texte: String = h.iter().map(|(t, w)| format!("{t} {w:.3}\n")).collect();
            let _ = fs::write(fichier, texte);
        }
        _ => {
            let _ = fs::remove_file(fichier);
        }
    }
}

/// Consommation instantanée (en watts) et autonomie restante
pub fn consommation() -> Option<(f64, Autonomie)> {
    let f = historique_conso().unwrap_or_default();
    consommation_dans(std::path::Path::new("/sys/class/power_supply"), &f, maintenant_s())
}

fn consommation_dans(sys: &std::path::Path, fichier: &std::path::Path, maintenant: u64) -> Option<(f64, Autonomie)> {
    let (watts, decharge, energie) = mesure_dans(sys)?;
    if watts <= 0.05 || !decharge {
        return Some((watts, Autonomie::Aucune));
    }
    let Some(energie) = energie else { return Some((watts, Autonomie::Aucune)) };
    let h = lire_historique(fichier, maintenant);
    let recul = h.first().map(|(t, _)| maintenant - t).unwrap_or(0);
    if recul < RECUL_MIN_CONSO {
        return Some((watts, Autonomie::Calcul));
    }
    let moyenne = (h.iter().map(|(_, w)| w).sum::<f64>() + watts) / (h.len() as f64 + 1.0);
    let heures = energie / moyenne;
    Some((watts, if heures < 48.0 { Autonomie::Heures(heures) } else { Autonomie::Aucune }))
}

/// Arrondi honnête : au quart d'heure au-delà d'une heure, à 5 minutes en dessous
pub fn arrondir_autonomie(heures: f64) -> (u32, u32) {
    let minutes = (heures * 60.0).max(0.0);
    let pas = if minutes >= 60.0 { 15.0 } else { 5.0 };
    let m = ((minutes / pas).round() * pas).max(5.0) as u32;
    (m / 60, m % 60)
}

fn fichier_option_luminosite() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))?;
    Some(base.join("soleos").join("luminosite-batterie"))
}

/// Option « baisser la luminosité sur batterie »
pub fn option_luminosite() -> bool {
    fichier_option_luminosite().map(|f| f.exists()).unwrap_or(false)
}

pub fn choisir_option_luminosite(oui: bool) {
    if let Some(f) = fichier_option_luminosite() {
        if oui {
            if let Some(d) = f.parent() {
                let _ = fs::create_dir_all(d);
            }
            let _ = fs::write(f, "oui\n");
        } else {
            let _ = fs::remove_file(f);
        }
    }
}

pub fn luminosite_actuelle() -> Option<u32> {
    // Seulement un vrai rétroéclairage d'écran (pas les voyants du clavier)
    if fs::read_dir("/sys/class/backlight").map(|mut d| d.next().is_none()).unwrap_or(true) {
        return None;
    }
    let o = Command::new("brightnessctl").args(["-m", "-c", "backlight"]).output().ok()?;
    // « intel_backlight,backlight,12000,63%,19200 »
    String::from_utf8_lossy(&o.stdout).lines().next()?.split(',').nth(3)?.trim_end_matches('%').parse().ok()
}

/// Chargeur débranché : luminosité baissée de 30 % ; rebranché : luminosité d'avant
pub fn luminosite_selon_alimentation(secteur: bool) {
    if !option_luminosite() {
        return;
    }
    let Some(d) = std::env::var_os("XDG_RUNTIME_DIR") else { return };
    let memo = std::path::PathBuf::from(d).join("soleos-luminosite-avant");
    if secteur {
        if let Some(v) = fs::read_to_string(&memo).ok().and_then(|t| t.trim().parse::<u32>().ok()) {
            let _ = Command::new("brightnessctl").args(["-q", "set", &format!("{v}%")]).status();
        }
        let _ = fs::remove_file(&memo);
    } else if let Some(v) = luminosite_actuelle() {
        let _ = fs::write(&memo, v.to_string());
        let nouvelle = ((v as f32) * 0.7).round().max(10.0) as u32;
        let _ = Command::new("brightnessctl").args(["-q", "set", &format!("{nouvelle}%")]).status();
    }
}

/// Prénom donné à l'installation (champ « nom complet » du compte), s'il a été choisi
pub fn prenom() -> Option<String> {
    if let Ok(p) = std::env::var("SOLEOS_TEST_PRENOM") {
        return Some(p).filter(|p| !p.is_empty());
    }
    let compte = gtk::glib::user_name().to_string_lossy().to_string();
    // Relu dans /etc/passwd à chaque fois (glib garde l'ancien : le prénom peut changer dans Réglages)
    let gecos = std::fs::read_to_string("/etc/passwd").ok().and_then(|t| {
        t.lines().find_map(|l| {
            let c: Vec<&str> = l.split(':').collect();
            (c.len() > 4 && c[0] == compte).then(|| c[4].to_string())
        })
    });
    let nom = gecos.unwrap_or_else(|| gtk::glib::real_name().to_string_lossy().to_string())
        .split(',').next().unwrap_or("").trim().to_string();
    // Compte pas encore personnalisé : « SoleOS » (clé USB, avant l'assistant de bienvenue)
    if nom.is_empty() || nom == "Unknown" || nom.eq_ignore_ascii_case(&compte) || nom.eq_ignore_ascii_case("soleos") || nom.eq_ignore_ascii_case("soleos") {
        return None;
    }
    Some(nom)
}

/// Luminosité de l'écran intégré (5 % au minimum : l'écran ne devient jamais noir)
pub fn regler_luminosite(pourcent: u32) {
    let v = pourcent.clamp(5, 100);
    let _ = Command::new("brightnessctl").args(["-q", "-c", "backlight", "set", &format!("{v}%")]).status();
}

/// Une carte Bluetooth est présente
pub fn bluetooth_present() -> bool {
    fs::read_dir("/sys/class/bluetooth").map(|mut d| d.next().is_some()).unwrap_or(false)
}

/// Mode nuit (v13.1) : écran plus chaud (4 000 K) tant qu'il est activé ; choix gardé ici
fn fichier_mode_nuit() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))?;
    Some(base.join("soleos/mode-nuit"))
}

pub fn mode_nuit() -> bool {
    fichier_mode_nuit().map(|f| f.exists()).unwrap_or(false)
}

fn lancer_wlsunset() {
    // Jour 4 001 K, nuit 4 000 K : la même couleur chaude à toute heure. Léger (un petit
    // programme qui ne tourne que si le mode nuit est activé).
    if let Ok(mut e) = Command::new("wlsunset").args(["-t", "4000", "-T", "4001", "-S", "06:00", "-s", "18:00"]).spawn() {
        std::thread::spawn(move || {
            let _ = e.wait();
        });
    }
}

pub fn choisir_mode_nuit(oui: bool) {
    let Some(f) = fichier_mode_nuit() else { return };
    let _ = Command::new("pkill").args(["-x", "wlsunset"]).status();
    if oui {
        if let Some(d) = f.parent() {
            let _ = fs::create_dir_all(d);
        }
        let _ = fs::write(&f, "oui\n");
        lancer_wlsunset();
    } else {
        let _ = fs::remove_file(&f);
    }
}

/// Ouverture de session : le mode nuit reprend s'il était activé
pub fn mode_nuit_au_demarrage() {
    let deja = Command::new("pgrep").args(["-x", "wlsunset"]).output().map(|o| o.status.success()).unwrap_or(false);
    if mode_nuit() && !deja {
        lancer_wlsunset();
    }
}

/// Mode grand confort (v1) : textes plus grands (125 %) et curseur plus grand, pour toutes les
/// applications ; choix gardé ici
fn fichier_grand_confort() -> Option<std::path::PathBuf> {
    fichier_mode_nuit().map(|f| f.with_file_name("grand-confort"))
}

pub fn grand_confort() -> bool {
    fichier_grand_confort().map(|f| f.exists()).unwrap_or(false)
}

pub fn choisir_grand_confort(oui: bool) {
    if let Some(f) = fichier_grand_confort() {
        if oui {
            if let Some(d) = f.parent() {
                let _ = fs::create_dir_all(d);
            }
            let _ = fs::write(&f, "oui\n");
        } else {
            let _ = fs::remove_file(&f);
        }
    }
    let (texte, curseur) = if oui { ("1.25", "40") } else { ("1.0", "24") };
    let _ = Command::new("gsettings").args(["set", "org.gnome.desktop.interface", "text-scaling-factor", texte]).status();
    let _ = Command::new("gsettings").args(["set", "org.gnome.desktop.interface", "cursor-size", curseur]).status();
}

#[cfg(test)]
mod tests_batterie {
    fn fausse_batterie(nom: &str, statut: &str, courant: u32) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("soleos-conso-{nom}"));
        let _ = std::fs::remove_dir_all(&d);
        let b = d.join("BAT0");
        std::fs::create_dir_all(&b).unwrap();
        for (f, v) in [("type", "Battery"), ("status", statut), ("charge_now", "4104000"), ("charge_full", "5195000"),
            ("voltage_now", "12301000"), ("voltage_min_design", "11550000"), ("current_now", &courant.to_string())] {
            std::fs::write(b.join(f), v).unwrap();
        }
        d
    }

    #[test]
    fn autonomie_realiste_chuwi() {
        // Chiffres réels du Chuwi (1er décembre 2026) : 7 h 41 affichées avant, pour 55 Wh réels
        let d = fausse_batterie("chuwi", "Discharging", 482000);
        let h = d.join("historique");
        let _ = std::fs::remove_file(&h);
        // Pas encore de recul : « Calcul de l'autonomie… »
        assert_eq!(consommation_dans(&d, &h, 1000).unwrap().1, Autonomie::Calcul);
        // 10 minutes : 5 min à 6 W puis 5 min à 12 W (navigateur, vidéo)
        for i in 0..20u64 {
            let ma = if i < 10 { 482000 } else { 975000 };
            std::fs::write(d.join("BAT0/current_now"), ma.to_string()).unwrap();
            noter_consommation_dans(&d, &h, 1000 + i * 30);
        }
        let (w, a) = consommation_dans(&d, &h, 1000 + 20 * 30).unwrap();
        assert!(w > 11.0);
        let Autonomie::Heures(x) = a else { panic!("{a:?}") };
        // 4,104 Ah × 11,55 V × 0,9 = 42,7 Wh (≈ 55 Wh × 78 %) ; moyenne ≈ 9,1 W → ≈ 4 h 40
        assert!(x > 4.2 && x < 5.0, "{x}");
        assert_eq!(arrondir_autonomie(x), (4, 45));
        // Chargeur branché : plus d'autonomie, historique effacé
        std::fs::write(d.join("BAT0/status"), "Charging").unwrap();
        noter_consommation_dans(&d, &h, 2000);
        assert!(!h.exists());
        assert_eq!(consommation_dans(&d, &h, 2000).unwrap().1, Autonomie::Aucune);
        // Mesures trop anciennes (veille) : oubliées
        std::fs::write(d.join("BAT0/status"), "Discharging").unwrap();
        std::fs::write(&h, "100 6.0\n").unwrap();
        assert_eq!(consommation_dans(&d, &h, 5000).unwrap().1, Autonomie::Calcul);
    }

    #[test]
    fn arrondi_autonomie() {
        assert_eq!(arrondir_autonomie(7.0 + 41.0 / 60.0), (7, 45));
        assert_eq!(arrondir_autonomie(0.4), (0, 25));
        assert_eq!(arrondir_autonomie(0.01), (0, 5));
    }

    use super::*;
    use std::fs;

    fn source(d: &std::path::Path, nom: &str, fichiers: &[(&str, &str)]) {
        let p = d.join(nom);
        fs::create_dir_all(&p).unwrap();
        for (f, v) in fichiers {
            fs::write(p.join(f), format!("{v}\n")).unwrap();
        }
    }

    #[test]
    fn chargeur_branche() {
        let d = std::env::temp_dir().join(format!("soleos-bat-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        source(&d, "BAT0", &[("type", "Battery"), ("capacity", "82"), ("status", "Discharging")]);
        source(&d, "ACAD", &[("type", "Mains"), ("online", "0")]);
        source(&d, "hid-souris", &[("type", "Battery"), ("capacity", "5"), ("status", "Discharging"), ("scope", "Device")]);
        assert_eq!(batterie_dans(&d), Some((82, false)));
        // Branché, batterie qui ne charge pas (pleine à 82 %, limite de charge) : en charge quand même
        source(&d, "ACAD", &[("type", "Mains"), ("online", "1")]);
        source(&d, "BAT0", &[("type", "Battery"), ("capacity", "82"), ("status", "Not charging")]);
        assert_eq!(batterie_dans(&d), Some((82, true)));
        // Chargeur USB-C seul
        source(&d, "ACAD", &[("type", "Mains"), ("online", "0")]);
        source(&d, "ucsi", &[("type", "USB"), ("online", "1")]);
        source(&d, "BAT0", &[("type", "Battery"), ("capacity", "40"), ("status", "Discharging")]);
        assert_eq!(batterie_dans(&d), Some((40, true)));
        let _ = fs::remove_dir_all(&d);
    }
}
