//! © 2026 GDH – créé par Giuseppe D'Arco – SPDX-License-Identifier: LicenseRef-SoleOS (licence non commerciale, voir LICENSE)
//!
//! (v1.3) Réglages → Imprimantes → « Propriétés » : une petite page simple, sans être
//! administrateur :
//! - niveaux d'encre / de toner (attributs IPP « marker-* », lus avec ipptool) ;
//! - réglages par défaut de l'utilisateur (lpoptions, ~/.cups/lpoptions) : papier, couleur ou
//!   noir et blanc, recto-verso, qualité — repris par les fenêtres d'impression ;
//! - informations (modèle, adresse, état) et lien vers la page web de l'imprimante.

use std::collections::HashMap;
use std::process::Command;

use gtk::prelude::*;

use crate::tr::{n_, tr, trv};
use crate::wifi::en_fond;

// ---------------------------------------------------------------------
//  Lecture (fonctions pures, testées)
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct OptionImpr {
    pub cle: String,
    pub choix: Vec<String>,
    pub actuel: String,
}

/// `lpoptions -p NOM -l` : « PageSize/Media Size: Letter *A4 Legal »
pub fn analyser_options(texte: &str) -> Vec<OptionImpr> {
    let mut v = Vec::new();
    for l in texte.lines() {
        let Some((tete, valeurs)) = l.split_once(':') else { continue };
        let cle = tete.split('/').next().unwrap_or("").trim().to_string();
        if cle.is_empty() || cle.contains(' ') {
            continue;
        }
        let mut actuel = String::new();
        let choix: Vec<String> = valeurs
            .split_whitespace()
            .map(|c| match c.strip_prefix('*') {
                Some(c) => {
                    actuel = c.to_string();
                    c.to_string()
                }
                None => c.to_string(),
            })
            .collect();
        if choix.is_empty() {
            continue;
        }
        if actuel.is_empty() {
            actuel = choix[0].clone();
        }
        v.push(OptionImpr { cle, choix, actuel });
    }
    v
}

/// `lpoptions -p NOM` : « copies=1 device-uri=ipp://… printer-make-and-model='Brother …' »
pub fn analyser_attributs(texte: &str) -> HashMap<String, String> {
    let mut m = HashMap::new();
    let mut chars = texte.trim().chars().peekable();
    loop {
        while chars.peek().is_some_and(|c| c.is_whitespace()) {
            chars.next();
        }
        let mut cle = String::new();
        while let Some(&c) = chars.peek() {
            if c == '=' || c.is_whitespace() {
                break;
            }
            cle.push(c);
            chars.next();
        }
        if cle.is_empty() {
            break;
        }
        let mut valeur = String::new();
        if chars.peek() == Some(&'=') {
            chars.next();
            let mut guillemet: Option<char> = None;
            while let Some(&c) = chars.peek() {
                match guillemet {
                    Some(g) if c == g => guillemet = None,
                    Some(_) => valeur.push(c),
                    None if c == '\'' || c == '"' => guillemet = Some(c),
                    None if c == '\\' => {
                        chars.next();
                        if let Some(&n) = chars.peek() {
                            valeur.push(n);
                        }
                    }
                    None if c.is_whitespace() => break,
                    None => valeur.push(c),
                }
                chars.next();
            }
        }
        m.insert(cle, valeur);
    }
    m
}

#[derive(Clone, Debug, PartialEq)]
pub struct Encre {
    pub nom: String,
    /// 0 à 100 ; négatif : inconnu (-1), « presque vide » (-3)…
    pub niveau: i32,
    /// « #RRGGBB » (vide si inconnu)
    pub couleur: String,
}

/// Sortie d'ipptool : lignes « marker-levels (1setOf integer) = 60,80,75,40 » (ou sans le type)
pub fn analyser_encres(texte: &str) -> Vec<Encre> {
    let mut champs: HashMap<&str, Vec<String>> = HashMap::new();
    for l in texte.lines() {
        let l = l.trim();
        for cle in ["marker-names", "marker-levels", "marker-colors"] {
            if let Some(reste) = l.strip_prefix(cle) {
                if let Some((_, valeurs)) = reste.split_once('=') {
                    champs.insert(cle, valeurs.split(',').map(|v| v.trim().to_string()).collect());
                }
            }
        }
    }
    let noms = champs.remove("marker-names").unwrap_or_default();
    let niveaux = champs.remove("marker-levels").unwrap_or_default();
    let couleurs = champs.remove("marker-colors").unwrap_or_default();
    niveaux
        .iter()
        .enumerate()
        .filter_map(|(i, n)| {
            let niveau = n.parse::<i32>().ok()?;
            let nom = noms.get(i).cloned().unwrap_or_else(|| format!("{}", i + 1));
            // « #00FFFF#FF00FF » (cartouche multicolore) : la première couleur
            let couleur = couleurs.get(i).map(|c| c.chars().take(7).collect::<String>()).filter(|c| c.len() == 7 && c.starts_with('#')).unwrap_or_default();
            Some(Encre { nom, niveau, couleur })
        })
        .collect()
}

/// Page web de l'imprimante (réglages avancés) d'après son adresse
pub fn adresse_web(uri: &str) -> Option<String> {
    let (schema, reste) = uri.split_once("://")?;
    if !matches!(schema, "ipp" | "ipps" | "http" | "https" | "socket" | "lpd") {
        return None;
    }
    let hote = reste.split(['/', '?']).next()?;
    // [IPv6]:port ou hôte:port
    let hote = if hote.starts_with('[') { hote.split(']').next().map(|h| format!("{h}]"))? } else { hote.split(':').next()?.to_string() };
    if hote.is_empty() || hote == "localhost" || hote.starts_with("127.") {
        return None;
    }
    Some(format!("http://{hote}/"))
}

/// « dnssd://Brother%20DCP-L3550CDW%20series._ipp._tcp.local/?uuid=… » → « Brother DCP-L3550CDW series »
pub fn nom_dnssd(uri: &str) -> Option<String> {
    let reste = uri.strip_prefix("dnssd://")?;
    let service = reste.split(['/', '?']).next()?;
    let nom = service.split("._").next()?;
    let mut octets = Vec::new();
    let b = nom.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&nom[i + 1..i + 3], 16) {
                octets.push(v);
                i += 3;
                continue;
            }
        }
        octets.push(b[i]);
        i += 1;
    }
    String::from_utf8(octets).ok().filter(|n| !n.is_empty())
}

/// Les 4 réglages simples, s'ils existent pour cette imprimante : (clé, titre)
fn reglages_simples(options: &[OptionImpr]) -> Vec<(OptionImpr, &'static str)> {
    let groupes: [(&[&str], &str); 4] = [
        (&["PageSize", "media"], n_("Papier")),
        (&["ColorModel", "print-color-mode", "ColorMode", "BRMonoColor"], n_("Couleur")),
        (&["Duplex", "sides", "BRDuplex"], n_("Recto-verso")),
        (&["cupsPrintQuality", "print-quality", "BRResolution"], n_("Qualité")),
    ];
    let mut v = Vec::new();
    for (cles, titre) in groupes {
        if let Some(o) = cles.iter().find_map(|c| options.iter().find(|o| o.cle == *c)) {
            if o.choix.len() > 1 {
                v.push((o.clone(), titre));
            }
        }
    }
    v
}

/// Valeur lisible (les autres : telles quelles, ex. « A4 », « Letter »)
pub fn valeur_lisible(cle: &str, v: &str) -> String {
    let l = v.to_lowercase();
    let t = match cle {
        "ColorModel" | "print-color-mode" | "ColorMode" | "BRMonoColor" => {
            if l.contains("gray") || l.contains("grey") || l.contains("mono") || l.contains("black") || l == "k" {
                n_("Noir et blanc")
            } else if l.contains("rgb") || l.contains("cmy") || l.contains("color") || l.contains("colour") || l == "auto" {
                if l == "auto" { n_("Automatique") } else { n_("Couleur") }
            } else {
                return v.to_string();
            }
        }
        "Duplex" | "sides" | "BRDuplex" => {
            if l == "none" || l == "one-sided" || l == "off" {
                n_("Non")
            } else if l.contains("notumble") || l.contains("long") {
                n_("Oui (bord long)")
            } else if l.contains("tumble") || l.contains("short") {
                n_("Oui (bord court)")
            } else {
                return v.to_string();
            }
        }
        "cupsPrintQuality" | "print-quality" => match l.as_str() {
            "draft" | "3" => n_("Brouillon"),
            "normal" | "4" => n_("Normale"),
            "high" | "5" => n_("Haute"),
            _ => return v.to_string(),
        },
        _ => return v.to_string(),
    };
    tr(t)
}

// ---------------------------------------------------------------------
//  Système (CUPS)
// ---------------------------------------------------------------------

fn sortie(prog: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(prog).args(args).env("LC_ALL", "C").output().ok()?;
    Some(String::from_utf8_lossy(&o.stdout).to_string())
}

pub struct Proprietes {
    pub attributs: HashMap<String, String>,
    pub options: Vec<OptionImpr>,
    pub encres: Vec<Encre>,
    pub web: Option<String>,
}

/// Requête IPP « Get-Printer-Attributes » limitée aux encres (fichier de test d'ipptool)
fn interroger_encres(uri: &str) -> Vec<Encre> {
    let dossier = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let f = dossier.join("soleos-encres.test");
    let test = "{\n NAME \"encres\"\n OPERATION Get-Printer-Attributes\n GROUP operation-attributes-tag\n \
                ATTR charset attributes-charset utf-8\n ATTR naturalLanguage attributes-natural-language en\n \
                ATTR uri printer-uri $uri\n ATTR keyword requested-attributes marker-names,marker-levels,marker-colors\n \
                STATUS successful-ok\n DISPLAY marker-names\n DISPLAY marker-levels\n DISPLAY marker-colors\n}\n";
    if std::fs::write(&f, test).is_err() {
        return Vec::new();
    }
    let r = sortie("ipptool", &["-T", "6", uri, &f.to_string_lossy()]).map(|t| analyser_encres(&t)).unwrap_or_default();
    let _ = std::fs::remove_file(&f);
    r
}

/// Adresse IPP de l'imprimante elle-même (« dnssd:// » : retrouvée sur le réseau par son nom)
fn adresse_ipp(uri: &str) -> Option<String> {
    if uri.starts_with("ipp://") || uri.starts_with("ipps://") {
        return Some(uri.to_string());
    }
    let nom = nom_dnssd(uri)?;
    let motif = format!("^{}$", regex_echapper(&nom));
    let t = sortie("ippfind", &["-T", "3", "_ipp._tcp", "--name", &motif, "--print"])?;
    t.lines().map(str::trim).find(|l| l.starts_with("ipp")).map(String::from)
}

fn regex_echapper(t: &str) -> String {
    t.chars().map(|c| if c.is_alphanumeric() || c == ' ' { c.to_string() } else { format!("\\{c}") }).collect()
}

/// Tout ce que montre la page (bloquant : à lancer en arrière-plan)
pub fn lire(nom: &str) -> Proprietes {
    let attributs = analyser_attributs(&sortie("lpoptions", &["-p", nom]).unwrap_or_default());
    let options = analyser_options(&sortie("lpoptions", &["-p", nom, "-l"]).unwrap_or_default());
    let uri = attributs.get("device-uri").cloned().unwrap_or_default();
    let directe = adresse_ipp(&uri);
    // Encres : l'imprimante elle-même d'abord, sinon ce que l'impression en sait (CUPS)
    let mut encres = directe.as_deref().map(interroger_encres).unwrap_or_default();
    if encres.is_empty() {
        encres = interroger_encres(&format!("ipp://localhost/printers/{nom}"));
    }
    let web = adresse_web(&uri).or_else(|| directe.as_deref().and_then(adresse_web));
    Proprietes { attributs, options, encres, web }
}

/// Réglage par défaut de l'utilisateur (~/.cups/lpoptions), sans administrateur
pub fn regler(nom: &str, cle: &str, valeur: &str) -> Result<(), String> {
    let o = Command::new("lpoptions").args(["-p", nom, "-o", &format!("{cle}={valeur}")]).output().map_err(|e| e.to_string())?;
    if o.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&o.stderr).trim().to_string())
    }
}

// ---------------------------------------------------------------------
//  Affichage
// ---------------------------------------------------------------------

fn texte(t: &str, classe: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(t));
    l.set_xalign(0.0);
    l.set_wrap(true);
    l.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    if !classe.is_empty() {
        l.add_css_class(classe);
    }
    l
}

/// (v1.3) Une cartouche dessinée : elle se vide comme la vraie, avec sa couleur
fn cartouche(e: &Encre) -> gtk::Box {
    let colonne = gtk::Box::new(gtk::Orientation::Vertical, 4);
    colonne.set_halign(gtk::Align::Center);
    let zone = gtk::DrawingArea::new();
    zone.set_content_width(46);
    zone.set_content_height(84);
    zone.set_halign(gtk::Align::Center);
    let (niveau, couleur) = (e.niveau, e.couleur.clone());
    zone.set_draw_func(move |_, cr, w, h| {
        let (w, h) = (w as f64, h as f64);
        let rect_arrondi = |x: f64, y: f64, l: f64, ht: f64, r: f64| {
            cr.new_sub_path();
            cr.arc(x + l - r, y + r, r, -std::f64::consts::FRAC_PI_2, 0.0);
            cr.arc(x + l - r, y + ht - r, r, 0.0, std::f64::consts::FRAC_PI_2);
            cr.arc(x + r, y + ht - r, r, std::f64::consts::FRAC_PI_2, std::f64::consts::PI);
            cr.arc(x + r, y + r, r, std::f64::consts::PI, 3.0 * std::f64::consts::FRAC_PI_2);
            cr.close_path();
        };
        // Petit bec en haut, corps arrondi
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.18);
        rect_arrondi(w * 0.32, 0.0, w * 0.36, 8.0, 3.0);
        let _ = cr.fill();
        rect_arrondi(2.0, 6.0, w - 4.0, h - 8.0, 10.0);
        cr.set_source_rgb(0.11, 0.15, 0.28);
        let _ = cr.fill_preserve();
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.22);
        cr.set_line_width(1.5);
        let _ = cr.stroke();
        // Encre : remplit depuis le bas
        let rgb = |i: usize| u8::from_str_radix(couleur.get(i..i + 2).unwrap_or("80"), 16).unwrap_or(128) as f64 / 255.0;
        let (r, g, b) = if couleur.len() == 7 { (rgb(1), rgb(3), rgb(5)) } else { (0.6, 0.6, 0.6) };
        let (r, g, b) = if r + g + b < 0.3 { (0.42, 0.44, 0.5) } else { (r, g, b) };
        let n = niveau.clamp(0, 100) as f64 / 100.0;
        if n > 0.0 {
            let haut = (h - 14.0) * n;
            cr.save().ok();
            rect_arrondi(5.0, 9.0, w - 10.0, h - 14.0, 7.0);
            cr.clip();
            cr.set_source_rgb(r, g, b);
            cr.rectangle(5.0, h - 5.0 - haut, w - 10.0, haut);
            let _ = cr.fill();
            // Reflet
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.25);
            cr.rectangle(9.0, h - 5.0 - haut, 5.0, haut);
            let _ = cr.fill();
            cr.restore().ok();
        }
    });
    colonne.append(&zone);
    let (texte_niveau, classe) = match e.niveau {
        0..=10 | -3 => (if e.niveau == -3 { tr("presque vide") } else { format!("{} %", e.niveau) }, "encre-basse"),
        11..=100 => (format!("{} %", e.niveau), "encre-niveau"),
        _ => (tr("inconnu"), "encre-niveau"),
    };
    let l = texte(&texte_niveau, classe);
    l.set_halign(gtk::Align::Center);
    l.set_wrap(false);
    colonne.append(&l);
    // « Cyan Toner » → « Cyan »
    let court = e.nom.replace(" Toner", "").replace(" Cartridge", "").replace(" Ink", "").replace(" toner", "");
    let n = texte(&court, "encre-nom");
    n.set_halign(gtk::Align::Center);
    n.set_wrap(false);
    n.set_max_width_chars(10);
    n.set_ellipsize(gtk::pango::EllipsizeMode::End);
    colonne.append(&n);
    colonne
}

/// Cadre arrondi avec un titre
fn cadre(titre: &str) -> (gtk::Box, gtk::Box) {
    let c = gtk::Box::new(gtk::Orientation::Vertical, 10);
    c.add_css_class("carte-proprietes");
    let t = texte(titre, "titre-carte-proprietes");
    c.append(&t);
    let contenu = gtk::Box::new(gtk::Orientation::Vertical, 8);
    c.append(&contenu);
    (c, contenu)
}

const STYLE: &str = r#"
button.envoye, button.envoye:disabled { background: #16a34a; background-image: none; color: white; opacity: 1; box-shadow: none; }
button.envoye label, button.envoye:disabled label { color: white; }
label.message-succes { color: #4ade80; }
.carte-proprietes { background-color: #141c36; border: 1px solid #26304f; border-radius: 14px; padding: 14px 16px; }
.titre-carte-proprietes { font-weight: 700; font-size: 13px; color: #ffc23d; }
.encre-niveau { font-weight: 600; font-size: 13px; }
.encre-basse { font-weight: 700; font-size: 13px; color: #ff9f1c; }
.encre-nom { font-size: 11px; color: #9aa6c4; }
.modele-imprimante { font-weight: 600; font-size: 14px; }
button.lien-imprimante { border-radius: 16px; padding: 4px 14px; background-image: none; background-color: #1c2647; border: 1px solid #3a4a7a; box-shadow: none; }
button.lien-imprimante:hover { border-color: #ffc23d; }
.reglage-impr { padding: 4px 0; }
"#;

fn charger_style() {
    thread_local!(static FAIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if FAIT.with(|f| f.replace(true)) {
        return;
    }
    if let Some(ecran) = gtk::gdk::Display::default() {
        let p = gtk::CssProvider::new();
        #[allow(deprecated)]
        p.load_from_data(STYLE);
        gtk::style_context_add_provider_for_display(&ecran, &p, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1);
    }
}

/// Remplit `boite` avec les propriétés de l'imprimante `nom` (lecture en arrière-plan)
pub fn remplir(boite: &gtk::Box, nom: &str) {
    while let Some(e) = boite.first_child() {
        boite.remove(&e);
    }
    boite.append(&texte(&tr("Lecture des propriétés…"), "texte-info"));
    let (b, n) = (boite.downgrade(), nom.to_string());
    en_fond(move || lire(&n), move |p| {
        if let Some(boite) = b.upgrade() {
            afficher(&boite, p);
        }
    });
}

fn afficher(boite: &gtk::Box, p: Proprietes) {
    while let Some(e) = boite.first_child() {
        boite.remove(&e);
    }
    let nom = boite.widget_name().to_string();
    // Encres : de petites cartouches qui se vident
    let (c, contenu) = cadre(&tr("Niveaux d'encre"));
    if p.encres.is_empty() {
        contenu.append(&texte(&tr("Cette imprimante n'indique pas ses niveaux d'encre (ou n'est pas allumée)."), "texte-info"));
    } else {
        let rangee = gtk::Box::new(gtk::Orientation::Horizontal, 22);
        rangee.set_halign(gtk::Align::Start);
        rangee.set_margin_start(6);
        for e in &p.encres {
            rangee.append(&cartouche(e));
        }
        contenu.append(&rangee);
    }
    boite.append(&c);
    // Réglages par défaut
    let simples = reglages_simples(&p.options);
    if !simples.is_empty() {
        let (c, contenu) = cadre(&tr("Réglages par défaut (pour toutes vos impressions)"));
        let info = texte("", "texte-info");
        info.set_visible(false);
        let mut premier = true;
        for (o, titre) in simples {
            if !premier {
                contenu.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
            }
            premier = false;
            let l = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            l.add_css_class("reglage-impr");
            let t = texte(&tr(titre), "");
            t.set_hexpand(true);
            t.set_wrap(false);
            l.append(&t);
            let lisibles: Vec<String> = o.choix.iter().map(|c| valeur_lisible(&o.cle, c)).collect();
            let liste = gtk::DropDown::from_strings(&lisibles.iter().map(String::as_str).collect::<Vec<_>>());
            if let Some(i) = o.choix.iter().position(|c| *c == o.actuel) {
                liste.set_selected(i as u32);
            }
            let (n, cle, choix, info2) = (nom.clone(), o.cle.clone(), o.choix.clone(), info.clone());
            liste.connect_selected_notify(move |d| {
                let Some(v) = choix.get(d.selected() as usize).cloned() else { return };
                let (n, cle, info3) = (n.clone(), cle.clone(), info2.clone());
                en_fond(move || regler(&n, &cle, &v), move |r| {
                    info3.set_label(&match r {
                        Ok(()) => tr("Enregistré."),
                        Err(e) => trv("Échec : {e}", &[("e", &e)]),
                    });
                    info3.set_visible(true);
                });
            });
            l.append(&liste);
            contenu.append(&l);
        }
        contenu.append(&info);
        boite.append(&c);
    }
    // Informations
    let (c, contenu) = cadre(&tr("Informations"));
    let attr = |c: &str| p.attributs.get(c).cloned().unwrap_or_default();
    let modele = attr("printer-make-and-model");
    if !modele.is_empty() {
        contenu.append(&texte(&modele, "modele-imprimante"));
    }
    let uri = attr("device-uri");
    if !uri.is_empty() {
        contenu.append(&texte(&trv("Adresse : {adresse}", &[("adresse", &uri)]), "texte-info"));
    }
    if let Some(w) = p.web {
        let lien = gtk::Button::with_label(&tr("Ouvrir la page de l'imprimante (réglages avancés)"));
        lien.add_css_class("lien-imprimante");
        lien.set_halign(gtk::Align::Start);
        lien.connect_clicked(move |_| {
            let _ = std::process::Command::new("gio").args(["open", &w]).spawn();
        });
        contenu.append(&lien);
    }
    boite.append(&c);
}

/// Boîte des propriétés (cachée) à placer sous la ligne de l'imprimante `nom`
pub fn boite(nom: &str) -> gtk::Box {
    charger_style();
    let b = gtk::Box::new(gtk::Orientation::Vertical, 10);
    b.add_css_class("proprietes-imprimante");
    b.set_margin_start(30);
    b.set_margin_bottom(8);
    b.set_widget_name(nom);
    b.set_visible(false);
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options() {
        let o = analyser_options("PageSize/Media Size: Letter *A4 Legal\nDuplex/2-Sided Printing: *None DuplexNoTumble DuplexTumble\nColorModel/Color Mode: RGB *Gray\n");
        assert_eq!(o[0], OptionImpr { cle: "PageSize".into(), choix: vec!["Letter".into(), "A4".into(), "Legal".into()], actuel: "A4".into() });
        assert_eq!(o[1].actuel, "None");
        assert_eq!(o[2].actuel, "Gray");
        let s = reglages_simples(&o);
        assert_eq!(s.iter().map(|(o, t)| (o.cle.as_str(), *t)).collect::<Vec<_>>(), vec![("PageSize", "Papier"), ("ColorModel", "Couleur"), ("Duplex", "Recto-verso")]);
    }

    #[test]
    fn attributs() {
        let a = analyser_attributs("copies=1 device-uri=ipp://BRW1.local:631/ipp/print finishings=3 printer-make-and-model='Brother DCP-L3550CDW series' printer-info='Brother DCP\\-L3550CDW' printer-state=3");
        assert_eq!(a["device-uri"], "ipp://BRW1.local:631/ipp/print");
        assert_eq!(a["printer-make-and-model"], "Brother DCP-L3550CDW series");
        assert_eq!(a["printer-state"], "3");
    }

    #[test]
    fn encres() {
        let t = "\"/run/soleos-encres.test\":\n    Get-Printer-Attributes                                     [PASS]\n        marker-names (1setOf nameWithoutLanguage) = Black Toner,Cyan Toner,Magenta Toner,Yellow Toner\n        marker-levels (1setOf integer) = 60,80,-3,40\n        marker-colors (1setOf nameWithoutLanguage) = #000000,#00FFFF,#FF00FF,#FFFF00\n";
        let e = analyser_encres(t);
        assert_eq!(e.len(), 4);
        assert_eq!(e[0], Encre { nom: "Black Toner".into(), niveau: 60, couleur: "#000000".into() });
        assert_eq!(e[2].niveau, -3);
        assert_eq!(e[3].couleur, "#FFFF00");
        assert!(analyser_encres("Get-Printer-Attributes [FAIL]\n").is_empty());
        // Sans le type entre parenthèses
        assert_eq!(analyser_encres("marker-levels = 50\n")[0].niveau, 50);
    }

    #[test]
    fn adresses() {
        assert_eq!(adresse_web("ipp://BRW1.local:631/ipp/print").as_deref(), Some("http://BRW1.local/"));
        assert_eq!(adresse_web("socket://192.168.1.20:9100").as_deref(), Some("http://192.168.1.20/"));
        assert_eq!(adresse_web("ipp://[fe80::1]:631/ipp/print").as_deref(), Some("http://[fe80::1]/"));
        assert_eq!(adresse_web("usb://Brother/DCP?serial=1"), None);
        assert_eq!(adresse_web("ipp://localhost/printers/x"), None);
        assert_eq!(nom_dnssd("dnssd://Brother%20DCP-L3550CDW%20series._ipp._tcp.local/?uuid=e3").as_deref(), Some("Brother DCP-L3550CDW series"));
        assert_eq!(valeur_lisible("Duplex", "DuplexNoTumble"), "Oui (bord long)");
        assert_eq!(valeur_lisible("sides", "two-sided-short-edge"), "Oui (bord court)");
        assert_eq!(valeur_lisible("ColorModel", "Gray"), "Noir et blanc");
        assert_eq!(valeur_lisible("print-color-mode", "color"), "Couleur");
        assert_eq!(valeur_lisible("PageSize", "A4"), "A4");
    }
}
