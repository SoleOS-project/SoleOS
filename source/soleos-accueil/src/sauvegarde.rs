//! © 2026 GDH – créé par Giuseppe D'Arco – SPDX-License-Identifier: LicenseRef-SoleOS (licence non commerciale, voir LICENSE)
//!
//! Sauvegarde en un clic (SoleOS v1) : les dossiers personnels (Documents, Images, Musique,
//! Vidéos, Téléchargements, Bureau) sont copiés vers une clé USB, un disque ou un dossier du NAS.
//! - « Sauvegarder maintenant », ou automatiquement chaque semaine quand la destination est là ;
//! - rien n'est jamais effacé dans la sauvegarde (un fichier supprimé par erreur s'y retrouve) ;
//! - « Restaurer » ouvre la sauvegarde dans Fichiers : on y reprend ce qu'on veut.
//! Rien ne tourne en permanence : un contrôle léger toutes les heures.
//!
//! (v1.3) Historique : un fichier modifié n'est plus écrasé dans la sauvegarde ; son ancienne
//! version est rangée dans « Anciennes versions/<date de la sauvegarde> » (gardées 3 mois, les plus
//! anciennes effacées d'abord si le disque est presque plein). « Restaurer » montre les fichiers
//! tels qu'ils étaient à chaque sauvegarde et les reprend sans jamais écraser l'actuel.
//! Parade contre un rançongiciel : des documents chiffrés ne remplacent plus les bons.

use std::path::{Path, PathBuf};
use std::process::Command;

use gtk::{gio, glib};
use gtk::gio::prelude::*;

/// Dossier créé dans la destination
pub const DOSSIER: &str = "Sauvegarde SoleOS";
/// (v1.3) Anciennes versions des fichiers, dans DOSSIER, une par sauvegarde
pub const VERSIONS: &str = "Anciennes versions";
/// (v1.3) Dates des sauvegardes réussies (« 2026-11-30_2015 », une par ligne), dans DOSSIER
const HISTORIQUE: &str = ".historique-soleos";
/// (v1.3) Anciennes versions gardées 3 mois
const GARDER_JOURS: i64 = 92;

fn config() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("soleos"))
}

/// Destination choisie (dossier où « Sauvegarde SoleOS » est créé)
pub fn destination() -> Option<PathBuf> {
    let t = std::fs::read_to_string(config()?.join("sauvegarde-destination")).ok()?;
    let t = t.trim();
    (!t.is_empty()).then(|| PathBuf::from(t))
}

pub fn choisir_destination(d: &Path) {
    if let Some(c) = config() {
        let _ = std::fs::create_dir_all(&c);
        let _ = std::fs::write(c.join("sauvegarde-destination"), d.to_string_lossy().as_bytes());
    }
}

pub fn automatique() -> bool {
    config().map(|c| c.join("sauvegarde-auto").exists()).unwrap_or(false)
}

pub fn choisir_automatique(oui: bool) {
    if let Some(c) = config() {
        let _ = std::fs::create_dir_all(&c);
        let f = c.join("sauvegarde-auto");
        if oui {
            let _ = std::fs::write(f, "oui\n");
        } else {
            let _ = std::fs::remove_file(f);
        }
    }
}

/// Date de la dernière sauvegarde réussie (secondes depuis 1970)
pub fn derniere() -> Option<i64> {
    std::fs::read_to_string(config()?.join("sauvegarde-derniere")).ok()?.trim().parse().ok()
}

/// « mardi 4 novembre à 18:20 », dans la langue de l'ordinateur
pub fn derniere_texte() -> Option<String> {
    let t = derniere()?;
    let d = glib::DateTime::from_unix_local(t).ok()?;
    d.format(&crate::tr::tr("%A %-e %B à %H:%M")).ok().map(|s| s.to_string())
}

/// Dossiers personnels sauvegardés (ceux qui existent)
fn sources() -> Vec<PathBuf> {
    let maison = glib::home_dir();
    let mut v = Vec::new();
    for d in [
        glib::UserDirectory::Documents,
        glib::UserDirectory::Pictures,
        glib::UserDirectory::Music,
        glib::UserDirectory::Videos,
        glib::UserDirectory::Downloads,
        glib::UserDirectory::Desktop,
    ] {
        if let Some(p) = glib::user_special_dir(d) {
            if p != maison && p.is_dir() && !v.contains(&p) {
                v.push(p);
            }
        }
    }
    v
}

/// La destination est-elle là (clé branchée, NAS ouvert) et accessible en écriture ?
pub fn disponible() -> Option<PathBuf> {
    let d = destination()?;
    if !d.is_dir() {
        return None;
    }
    let essai = d.join(".soleos-essai");
    std::fs::write(&essai, b"ok").ok()?;
    let _ = std::fs::remove_file(essai);
    Some(d)
}

/// Copie (bloquante, à lancer en arrière-plan). Rien n'est effacé dans la sauvegarde.
pub fn sauvegarder() -> Result<(), String> {
    sauvegarder_avec(|_| {})
}

/// (v1.3) Une seule sauvegarde à la fois, même entre programmes (accueil : sauvegarde
/// automatique ; app Sauvegarde) : petit fichier verrou avec le numéro du programme
struct Verrou(PathBuf);
impl Verrou {
    fn prendre() -> Option<Verrou> {
        let f = glib::user_runtime_dir().join("soleos-sauvegarde.verrou");
        for _ in 0..2 {
            match std::fs::OpenOptions::new().write(true).create_new(true).open(&f) {
                Ok(mut o) => {
                    use std::io::Write;
                    let _ = write!(o, "{}", std::process::id());
                    return Some(Verrou(f));
                }
                Err(_) => {
                    // Programme arrêté en pleine sauvegarde : verrou abandonné, on le reprend
                    let pid = std::fs::read_to_string(&f).unwrap_or_default();
                    let vivant = !pid.trim().is_empty() && Path::new("/proc").join(pid.trim()).exists();
                    if vivant {
                        return None;
                    }
                    let _ = std::fs::remove_file(&f);
                }
            }
        }
        None
    }
}
impl Drop for Verrou {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Une sauvegarde est-elle en cours (dans ce programme ou un autre) ?
pub fn en_cours() -> bool {
    let f = glib::user_runtime_dir().join("soleos-sauvegarde.verrou");
    let pid = std::fs::read_to_string(&f).unwrap_or_default();
    !pid.trim().is_empty() && Path::new("/proc").join(pid.trim()).exists()
}

/// Comme `sauvegarder`, avec l'avancement (0.0 à 1.0) à chaque étape
pub fn sauvegarder_avec(progres: impl Fn(f64)) -> Result<(), String> {
    let Some(_verrou) = Verrou::prendre() else {
        return Err(crate::tr::tr("Une sauvegarde est déjà en cours."));
    };
    sauvegarder_vraiment(&progres)
}

/// « 2026-11-30_2015 » (heure locale) : nom du dossier d'anciennes versions et ligne d'historique
pub fn horodatage(d: &glib::DateTime) -> String {
    d.format("%Y-%m-%d_%H%M").map(|g| g.to_string()).unwrap_or_default()
}

/// « 12,345,678  45%   1.20MB/s  0:00:10 » (rsync --info=progress2) → 45
pub fn pourcentage_rsync(ligne: &str) -> Option<u32> {
    ligne.split_whitespace().find_map(|m| m.strip_suffix('%')?.parse::<u32>().ok()).filter(|p| *p <= 100)
}

fn sauvegarder_vraiment(progres: &dyn Fn(f64)) -> Result<(), String> {
    let d = disponible().ok_or_else(|| crate::tr::tr("La destination n'est pas disponible (clé débranchée ou NAS non ouvert ?)."))?;
    let cible = d.join(DOSSIER);
    std::fs::create_dir_all(&cible).map_err(|e| e.to_string())?;
    let maintenant = glib::DateTime::now_local().map_err(|e| e.to_string())?;
    let date = horodatage(&maintenant);
    let versions = cible.join(VERSIONS).join(&date);
    let liste = sources();
    let n = liste.len().max(1) as f64;
    // (v1.3) Pas de mise en veille pendant la copie (sur batterie, la veille vient après
    // 20 minutes sans rien toucher) : un petit programme garde le « verrou » le temps de la copie.
    // S'il ne peut pas démarrer, la sauvegarde se fait quand même.
    let mut sans_veille = Command::new("systemd-inhibit")
        .args(["--what=sleep", "--who=SoleOS", "--why=Sauvegarde en cours", "--mode=block", "sleep", "86400"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok();
    struct Fin<'a>(&'a mut Option<std::process::Child>);
    impl Drop for Fin<'_> {
        fn drop(&mut self) {
            if let Some(c) = self.0.as_mut() {
                let _ = c.kill();
                let _ = c.wait();
            }
        }
    }
    let _fin = Fin(&mut sans_veille);
    let mut erreurs = Vec::new();
    progres(0.0);
    for (i, s) in liste.iter().enumerate() {
        let nom = s.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        // -r -t : dossiers et dates (fonctionne aussi sur les clés USB en FAT/exFAT) ;
        // les liens (raccourcis du bureau) ne sont pas suivis : pas de copie en double.
        // (v1.3) --backup : un fichier qui va être remplacé part dans « Anciennes versions »
        let enfant = Command::new("rsync")
            .args(["-rt", "--modify-window=2", "--exclude=.cache", "--exclude=.Trash-*", "--info=progress2", "--no-inc-recursive", "--backup"])
            .arg(format!("--backup-dir={}", versions.join(&nom).display()))
            .arg(format!("{}/", s.display()))
            .arg(cible.join(&nom))
            .env("LC_ALL", "C")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn();
        let mut enfant = match enfant {
            Ok(e) => e,
            Err(e) => {
                erreurs.push(e.to_string());
                continue;
            }
        };
        // Avancement : rsync réécrit sa ligne avec « \r »
        if let Some(mut sortie) = enfant.stdout.take() {
            use std::io::Read;
            let mut tampon = [0u8; 4096];
            let mut ligne = Vec::new();
            while let Ok(k) = sortie.read(&mut tampon) {
                if k == 0 {
                    break;
                }
                for &o in &tampon[..k] {
                    if o == b'\r' || o == b'\n' {
                        if let Some(p) = pourcentage_rsync(&String::from_utf8_lossy(&ligne)) {
                            progres((i as f64 + p as f64 / 100.0) / n);
                        }
                        ligne.clear();
                    } else {
                        ligne.push(o);
                    }
                }
            }
        }
        let mut erreur = String::new();
        if let Some(mut e) = enfant.stderr.take() {
            use std::io::Read;
            let _ = e.read_to_string(&mut erreur);
        }
        match enfant.wait() {
            Ok(st) if st.success() || st.code() == Some(24) => {}
            Ok(_) => erreurs.push(format!("{nom} : {}", erreur.lines().last().unwrap_or("").trim())),
            Err(e) => erreurs.push(e.to_string()),
        }
        progres((i + 1) as f64 / n);
    }
    if !erreurs.is_empty() {
        return Err(erreurs.join(" ; "));
    }
    {
        use std::io::Write;
        if let Ok(mut h) = std::fs::OpenOptions::new().create(true).append(true).open(cible.join(HISTORIQUE)) {
            let _ = writeln!(h, "{date}");
        }
    }
    nettoyer_versions(&cible, &maintenant);
    if let Some(c) = config() {
        let _ = std::fs::write(c.join("sauvegarde-derniere"), glib::DateTime::now_utc().map(|d| d.to_unix()).unwrap_or(0).to_string());
    }
    Ok(())
}

/// Dossiers d'anciennes versions, du plus ancien au plus récent
fn dossiers_versions(cible: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(cible.join(VERSIONS))
        .map(|d| d.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().to_string()).collect())
        .unwrap_or_default();
    v.retain(|n| n.len() == 15 && n.as_bytes()[10] == b'_');
    v.sort();
    v
}

/// Anciennes versions de plus de 3 mois effacées ; disque presque plein (moins de 10 % libres) :
/// les plus anciennes d'abord (jamais la sauvegarde elle-même)
fn nettoyer_versions(cible: &Path, maintenant: &glib::DateTime) {
    let limite = maintenant.add_days(-(GARDER_JOURS as i32)).map(|d| horodatage(&d)).unwrap_or_default();
    let mut liste = dossiers_versions(cible);
    while liste.first().is_some_and(|n| *n < limite) {
        let _ = std::fs::remove_dir_all(cible.join(VERSIONS).join(liste.remove(0)));
    }
    let presque_plein = || {
        gio::File::for_path(cible)
            .query_filesystem_info("filesystem::free,filesystem::size", gio::Cancellable::NONE)
            .map(|i| {
                let (libre, total) = (i.attribute_uint64("filesystem::free"), i.attribute_uint64("filesystem::size"));
                total > 0 && libre * 10 < total
            })
            .unwrap_or(false)
    };
    while !liste.is_empty() && presque_plein() {
        let _ = std::fs::remove_dir_all(cible.join(VERSIONS).join(liste.remove(0)));
    }
}

/// (v1.3) Sauvegardes disponibles pour « Restaurer », de la plus récente à la plus ancienne
/// (« 2026-11-30_2015 ») ; sauvegarde d'avant la v1.3 sans historique : la date de la dernière
pub fn dates() -> Vec<String> {
    let Some(d) = destination() else { return Vec::new() };
    let cible = d.join(DOSSIER);
    let mut v: Vec<String> = std::fs::read_to_string(cible.join(HISTORIQUE))
        .unwrap_or_default()
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| l.len() == 15)
        .collect();
    v.sort();
    v.dedup();
    if v.is_empty() && cible.is_dir() {
        if let Some(t) = derniere().and_then(|t| glib::DateTime::from_unix_local(t).ok()) {
            v.push(horodatage(&t));
        }
    }
    v.reverse();
    v
}

/// Un fichier tel qu'il était à une sauvegarde : `rel` = « Documents/Devis.docx » ;
/// `copie` = où le lire dans la sauvegarde
#[derive(Clone, Debug, PartialEq)]
pub struct FichierSauve {
    pub rel: PathBuf,
    pub copie: PathBuf,
}

fn parcourir(racine: &Path, rel: &Path, sortie: &mut Vec<PathBuf>) {
    let Ok(d) = std::fs::read_dir(racine.join(rel)) else { return };
    for e in d.flatten() {
        let r = rel.join(e.file_name());
        let Ok(t) = e.file_type() else { continue };
        if t.is_dir() {
            parcourir(racine, &r, sortie);
        } else if t.is_file() {
            sortie.push(r);
        }
    }
}

/// Fichiers tels qu'ils étaient à la sauvegarde `date` (la plus récente : la sauvegarde
/// elle-même). Pour un fichier modifié depuis : sa version rangée par la sauvegarde suivante.
pub fn fichiers_au(cible: &Path, date: &str, plus_recente: bool) -> Vec<FichierSauve> {
    let versions: Vec<String> = dossiers_versions(cible).into_iter().filter(|v| v.as_str() > date).collect();
    let fin_du_jour = glib::DateTime::from_local(
        date.get(0..4).and_then(|x| x.parse().ok()).unwrap_or(1970),
        date.get(5..7).and_then(|x| x.parse().ok()).unwrap_or(1),
        date.get(8..10).and_then(|x| x.parse().ok()).unwrap_or(1),
        date.get(11..13).and_then(|x| x.parse().ok()).unwrap_or(0),
        date.get(13..15).and_then(|x| x.parse().ok()).unwrap_or(0),
        59.0,
    )
    .map(|d| d.to_unix())
    .unwrap_or(i64::MAX);
    let mut actuels = Vec::new();
    let mut noms: Vec<PathBuf> = Vec::new();
    if let Ok(d) = std::fs::read_dir(cible) {
        for e in d.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n != VERSIONS && !n.starts_with('.') && e.path().is_dir() {
                noms.push(PathBuf::from(n));
            }
        }
    }
    for n in &noms {
        parcourir(cible, n, &mut actuels);
    }
    let mut v = Vec::new();
    for rel in actuels {
        if !plus_recente {
            // La version la plus proche APRÈS cette date : le fichier tel qu'il était alors
            if let Some(ver) = versions.iter().find(|ver| cible.join(VERSIONS).join(ver).join(&rel).is_file()) {
                v.push(FichierSauve { copie: cible.join(VERSIONS).join(ver).join(&rel), rel });
                continue;
            }
            // Jamais modifié depuis, mais apparu après cette date : il n'existait pas encore
            let date_copie = std::fs::metadata(cible.join(&rel)).ok().and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0);
            if date_copie > fin_du_jour + 120 {
                continue;
            }
        }
        v.push(FichierSauve { copie: cible.join(&rel), rel });
    }
    v.sort_by(|a, b| a.rel.cmp(&b.rel));
    v
}

/// (v1.3) Reprend un fichier de la sauvegarde dans son dossier, sans jamais écraser l'actuel :
/// « Devis.docx » existe déjà → « Devis (hier).docx ». Renvoie le chemin écrit.
pub fn reprendre(f: &FichierSauve, etiquette: &str) -> Result<PathBuf, String> {
    let mut morceaux = f.rel.components();
    let dossier = morceaux.next().map(|c| c.as_os_str().to_string_lossy().to_string()).unwrap_or_default();
    let reste: PathBuf = morceaux.collect();
    let base = sources()
        .into_iter()
        .find(|s| s.file_name().map(|n| n.to_string_lossy() == dossier).unwrap_or(false))
        .unwrap_or_else(|| glib::home_dir().join(&dossier));
    let voulu = base.join(&reste);
    let chemin = chemin_libre(&voulu, etiquette);
    if let Some(p) = chemin.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    std::fs::copy(&f.copie, &chemin).map_err(|e| e.to_string())?;
    Ok(chemin)
}

/// « Devis.docx » libre, sinon « Devis (hier).docx », « Devis (hier 2).docx »…
pub fn chemin_libre(voulu: &Path, etiquette: &str) -> PathBuf {
    if !voulu.exists() {
        return voulu.to_path_buf();
    }
    let nom = voulu.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let (tige, ext) = match nom.rfind('.') {
        Some(i) if i > 0 => (nom[..i].to_string(), nom[i..].to_string()),
        _ => (nom.clone(), String::new()),
    };
    for k in 1.. {
        let suffixe = if k == 1 { etiquette.to_string() } else { format!("{etiquette} {k}") };
        let c = voulu.with_file_name(format!("{tige} ({suffixe}){ext}"));
        if !c.exists() {
            return c;
        }
    }
    unreachable!()
}

/// (v1.3) « Aujourd'hui », « Hier », « Il y a 5 jours », « le 3 novembre »
pub fn date_lisible(date: &str, aujourdhui: &glib::DateTime) -> String {
    let (a, m, j) = (
        date.get(0..4).and_then(|x| x.parse::<i32>().ok()).unwrap_or(1970),
        date.get(5..7).and_then(|x| x.parse::<i32>().ok()).unwrap_or(1),
        date.get(8..10).and_then(|x| x.parse::<i32>().ok()).unwrap_or(1),
    );
    let Ok(jour) = glib::DateTime::from_local(a, m, j, 12, 0, 0.0) else { return date.to_string() };
    let Ok(midi) = glib::DateTime::from_local(aujourdhui.year(), aujourdhui.month(), aujourdhui.day_of_month(), 12, 0, 0.0) else { return date.to_string() };
    let ecart = (midi.to_unix() - jour.to_unix()) / 86400;
    match ecart {
        0 => crate::tr::tr("Aujourd'hui"),
        1 => crate::tr::tr("Hier"),
        2..=13 => crate::tr::trv("Il y a {n} jours", &[("n", &ecart.to_string())]),
        _ => jour.format(&crate::tr::tr("le %-e %B")).map(|g| g.to_string()).unwrap_or_else(|_| date.to_string()),
    }
}

/// (v1.3) La destination est-elle sur la clé d'installation de SoleOS (une nouvelle version
/// copiée sur la clé effacerait la sauvegarde) ?
/// Seulement d'après le contenu de la clé (pas son nom : « /media/soleos/… » est aussi le dossier
/// des clés du compte « soleos ») ; clé débranchée : on ne peut pas savoir, donc pas d'alerte.
pub fn est_cle_soleos(d: &Path) -> bool {
    let mut p = Some(d);
    while let Some(x) = p {
        if x.join("live/filesystem.squashfs").exists() || x.join(".disk/info").exists() && x.join("live").is_dir() {
            return true;
        }
        p = x.parent();
    }
    false
}

/// (v1.3) État pour l'app et la barre magique : (à l'abri ?, phrase)
pub fn etat() -> (bool, String) {
    let Some(d) = destination() else { return (false, crate::tr::tr("Aucune destination choisie.")) };
    let Some(t) = derniere() else { return (false, crate::tr::tr("Aucune sauvegarde pour l'instant.")) };
    let maintenant = glib::DateTime::now_utc().map(|d| d.to_unix()).unwrap_or(0);
    let jours = (maintenant - t) / 86400;
    if jours > 14 {
        return (false, crate::tr::trv("Pas de sauvegarde depuis {n} jours", &[("n", &jours.to_string())]));
    }
    let nom = d.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| d.to_string_lossy().to_string());
    // « hier à 18:20 », « aujourd'hui à 9:05 », « le 3 novembre à 10:00 »
    let quand = glib::DateTime::from_unix_local(t)
        .ok()
        .and_then(|d| {
            let maintenant = glib::DateTime::now_local().ok()?;
            let heure = d.format("%H:%M").ok()?.to_string();
            Some(crate::tr::trv("{jour} à {heure}", &[("jour", &date_lisible(&horodatage(&d), &maintenant).to_lowercase()), ("heure", &heure)]))
        })
        .unwrap_or_default();
    (true, crate::tr::trv("Tout est à l'abri : dernière sauvegarde {quand}, sur « {nom} »", &[("quand", &quand), ("nom", &nom)]))
}

/// Sauvegarde automatique due ? (activée, plus de 7 jours, destination présente)
pub fn due() -> bool {
    if !automatique() || disponible().is_none() {
        return false;
    }
    let maintenant = glib::DateTime::now_utc().map(|d| d.to_unix()).unwrap_or(0);
    derniere().map(|t| maintenant - t > 7 * 24 * 3600).unwrap_or(true)
}

/// Ouvre la sauvegarde dans Fichiers (pour reprendre un fichier)
pub fn ouvrir() {
    if let Some(d) = destination() {
        let p = d.join(DOSSIER);
        let chemin = if p.is_dir() { p } else { d };
        crate::lancer(&["nautilus", "--new-window", &chemin.to_string_lossy()]);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn cle_soleos_par_son_contenu() {
        let base = std::env::temp_dir().join("soleos-cle-test/media/soleos");
        let _ = std::fs::remove_dir_all(base.parent().unwrap());
        // Disque ordinaire monté dans /media/soleos (compte « soleos ») : pas d'alerte
        let disque = base.join("Disque Toshiba");
        std::fs::create_dir_all(&disque).unwrap();
        assert!(!super::est_cle_soleos(&disque));
        // Clé débranchée (Chuwi, 2 décembre 2026 : alerte affichée sans clé) : pas d'alerte
        assert!(!super::est_cle_soleos(&base.join("SOLEOS")));
        // Clé d'installation branchée : alerte, même dans un sous-dossier
        let cle = base.join("SOLEOS");
        std::fs::create_dir_all(cle.join("live")).unwrap();
        std::fs::write(cle.join("live/filesystem.squashfs"), "").unwrap();
        assert!(super::est_cle_soleos(&cle.join("Sauvegarde")));
    }

    use super::*;

    #[test]
    fn avancement_rsync() {
        assert_eq!(pourcentage_rsync("     12,345,678  45%    1.20MB/s    0:00:10 (xfr#3, to-chk=0/12)"), Some(45));
        assert_eq!(pourcentage_rsync("sending incremental file list"), None);
    }

    #[test]
    fn historique_et_reprise() {
        let t = std::env::temp_dir().join(format!("soleos-sv-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let c = t.join("Sauvegarde SoleOS");
        let ecrire = |p: &str, txt: &str| {
            let f = c.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, txt).unwrap();
        };
        // Sauvegarde du 1er : lettre v1 ; du 8 : lettre v2 (v1 rangée) ; du 15 : lettre v3 (v2 rangée)
        ecrire("Documents/lettre.txt", "v3");
        ecrire("Anciennes versions/2026-11-08_1000/Documents/lettre.txt", "v1");
        ecrire("Anciennes versions/2026-11-15_1000/Documents/lettre.txt", "v2");
        ecrire("Documents/vieux.txt", "toujours là");
        let lire = |v: &[FichierSauve], r: &str| v.iter().find(|f| f.rel == Path::new(r)).map(|f| std::fs::read_to_string(&f.copie).unwrap());
        assert_eq!(lire(&fichiers_au(&c, "2026-11-15_1000", true), "Documents/lettre.txt").as_deref(), Some("v3"));
        assert_eq!(lire(&fichiers_au(&c, "2026-11-08_1000", false), "Documents/lettre.txt").as_deref(), Some("v2"));
        assert_eq!(lire(&fichiers_au(&c, "2026-11-01_1000", false), "Documents/lettre.txt").as_deref(), Some("v1"));
        // Les anciennes versions ne sont jamais montrées comme un dossier
        assert!(fichiers_au(&c, "2026-11-15_1000", true).iter().all(|f| !f.rel.starts_with(VERSIONS)));
        // Reprise sans écraser
        let f = t.join("Devis.docx");
        assert_eq!(chemin_libre(&f, "hier"), f);
        std::fs::write(&f, "x").unwrap();
        assert_eq!(chemin_libre(&f, "hier"), t.join("Devis (hier).docx"));
        std::fs::write(t.join("Devis (hier).docx"), "x").unwrap();
        assert_eq!(chemin_libre(&f, "hier"), t.join("Devis (hier 2).docx"));
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn versions_de_plus_de_3_mois_effacees() {
        let c = std::env::temp_dir().join(format!("soleos-sv-net-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&c);
        for v in ["2026-08-01_1000", "2026-09-15_1000", "2026-11-20_1000"] {
            std::fs::create_dir_all(c.join(VERSIONS).join(v).join("Documents")).unwrap();
        }
        std::fs::create_dir_all(c.join("Documents")).unwrap();
        nettoyer_versions(&c, &glib::DateTime::from_local(2026, 11, 30, 20, 0, 0.0).unwrap());
        assert_eq!(dossiers_versions(&c), vec!["2026-09-15_1000".to_string(), "2026-11-20_1000".to_string()]);
        assert!(c.join("Documents").is_dir());
        let _ = std::fs::remove_dir_all(&c);
    }

    #[test]
    fn dates_lisibles() {
        let auj = glib::DateTime::from_local(2026, 11, 30, 20, 0, 0.0).unwrap();
        assert_eq!(date_lisible("2026-11-30_0800", &auj), "Aujourd'hui");
        assert_eq!(date_lisible("2026-11-29_2300", &auj), "Hier");
        assert_eq!(date_lisible("2026-11-23_1000", &auj), "Il y a 7 jours");
        assert!(date_lisible("2026-10-03_1000", &auj).contains('3'));
    }
}
