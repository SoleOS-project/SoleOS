//! (v1.3) Icônes des fichiers à la manière de Windows : quand l'utilisateur choisit lui-même un
//! logiciel par défaut pour un type de fichier (Fichiers → Ouvrir avec → « Toujours »), les
//! fichiers de ce type montrent une page avec le logo de ce logiciel.
//!
//! - Seulement les choix de l'utilisateur (~/.config/mimeapps.list) qui diffèrent des choix de
//!   SoleOS (/etc/xdg/mimeapps.list) : les icônes d'origine restent pour tout le reste.
//! - Rien n'est modifié hors du compte : une icône par type dans ~/.local/share/icons/hicolor,
//!   et une déclaration dans ~/.local/share/mime (base des types de l'utilisateur).
//! - Retour au logiciel d'origine : l'icône du thème revient.
//!
//! Lancé par soleos-icones-types.path (systemd utilisateur) quand mimeapps.list change, et à
//! l'ouverture de la session :  soleos-accueil --icones-types

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use gtk::{cairo, gdk, gdk_pixbuf};
use gtk::prelude::*;

const PREFIXE: &str = "soleos-type-";
const TAILLE: i32 = 256;

/// [Default Applications] d'un mimeapps.list : type → premier lanceur
pub fn lire_defauts(texte: &str) -> BTreeMap<String, String> {
    let mut defauts = BTreeMap::new();
    let mut dedans = false;
    for ligne in texte.lines() {
        let l = ligne.trim();
        if l.starts_with('[') {
            dedans = l == "[Default Applications]";
            continue;
        }
        if !dedans {
            continue;
        }
        let Some((t, v)) = l.split_once('=') else { continue };
        let Some(app) = v.split(';').map(str::trim).find(|a| !a.is_empty()) else { continue };
        defauts.insert(t.trim().to_string(), app.to_string());
    }
    defauts
}

/// Types dont l'utilisateur a choisi un autre logiciel que celui de SoleOS
pub fn choix_utilisateur(utilisateur: &str, systeme: &str) -> BTreeMap<String, String> {
    let sys = lire_defauts(systeme);
    lire_defauts(utilisateur)
        .into_iter()
        .filter(|(t, _)| !t.starts_with("x-scheme-handler/") && !t.starts_with("inode/") && t.contains('/'))
        .filter(|(t, app)| sys.get(t) != Some(app))
        .collect()
}

/// Nom d'icône propre à un type (lettres, chiffres, « - » et « . » seulement)
pub fn nom_icone(type_mime: &str) -> String {
    let s: String = type_mime
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '-' })
        .collect();
    format!("{PREFIXE}{s}")
}

fn echapper_xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Déclaration des icônes pour la base des types de l'utilisateur
pub fn xml_mime(types: &[String]) -> String {
    let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- SoleOS : icônes des types ouverts par un logiciel choisi par l utilisateur -->\n<mime-info xmlns=\"http://www.freedesktop.org/standards/shared-mime-info\">\n");
    for t in types {
        x.push_str(&format!("  <mime-type type=\"{}\"><icon name=\"{}\"/></mime-type>\n", echapper_xml(t), nom_icone(t)));
    }
    x.push_str("</mime-info>\n");
    x
}

/// Extension principale d'un type (« CBR »), lue dans la base des types
pub fn extension(globs2: &str, type_mime: &str) -> Option<String> {
    globs2
        .lines()
        .filter_map(|l| {
            let mut c = l.splitn(3, ':');
            let (_, t, g) = (c.next()?, c.next()?, c.next()?);
            (t == type_mime).then(|| g.split(':').next().unwrap_or(g).to_string())
        })
        .find_map(|g| {
            let e = g.strip_prefix("*.")?;
            (e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric())).then(|| e.to_uppercase())
        })
}

fn dossiers_applications(maison: &Path) -> Vec<PathBuf> {
    let mut d = vec![
        maison.join(".local/share/applications"),
        maison.join(".local/share/flatpak/exports/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
    ];
    let systeme = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    d.extend(systeme.split(':').filter(|s| !s.is_empty()).map(|s| PathBuf::from(s).join("applications")));
    d
}

/// Icône (fichier) du logiciel d'un lanceur
fn icone_logiciel(maison: &Path, lanceur: &str) -> Option<PathBuf> {
    let texte = dossiers_applications(maison).iter().find_map(|d| fs::read_to_string(d.join(lanceur)).ok())?;
    let nom = texte
        .lines()
        .skip_while(|l| l.trim() != "[Desktop Entry]")
        .find_map(|l| l.strip_prefix("Icon="))?
        .trim()
        .to_string();
    if let Some(f) = crate::applis::icone_dans(maison, &nom) {
        return Some(f);
    }
    // Logiciels du système (Debian) : hicolor, puis le thème Papirus, puis pixmaps
    for base in ["/usr/share/icons/hicolor", "/usr/local/share/icons/hicolor"] {
        for taille in ["256x256", "512x512", "128x128", "scalable", "96x96", "64x64", "48x48"] {
            for ext in ["png", "svg"] {
                let f = Path::new(base).join(taille).join("apps").join(format!("{nom}.{ext}"));
                if f.exists() {
                    return Some(f);
                }
            }
        }
    }
    for f in [
        format!("/usr/share/icons/Papirus/128x128/apps/{nom}.svg"),
        format!("/usr/share/icons/Papirus/64x64/apps/{nom}.svg"),
        format!("/usr/share/pixmaps/{nom}.png"),
        format!("/usr/share/pixmaps/{nom}.svg"),
        format!("/usr/share/pixmaps/{nom}.xpm"),
    ] {
        if Path::new(&f).exists() {
            return Some(PathBuf::from(f));
        }
    }
    None
}

/// Couleur moyenne (pixels assez opaques et assez colorés) d'un logo : couleur de la pastille
fn couleur_dominante(p: &gdk_pixbuf::Pixbuf) -> (f64, f64, f64) {
    let (w, h, n, rs) = (p.width() as usize, p.height() as usize, p.n_channels() as usize, p.rowstride() as usize);
    let octets = p.read_pixel_bytes();
    let (mut r, mut g, mut b, mut k) = (0.0, 0.0, 0.0, 0.0);
    for y in 0..h {
        for x in 0..w {
            let i = y * rs + x * n;
            if i + n > octets.len() {
                continue;
            }
            let a = if n == 4 { octets[i + 3] as f64 / 255.0 } else { 1.0 };
            let (pr, pg, pb) = (octets[i] as f64 / 255.0, octets[i + 1] as f64 / 255.0, octets[i + 2] as f64 / 255.0);
            let max = pr.max(pg).max(pb);
            let sat = if max > 0.0 { (max - pr.min(pg).min(pb)) / max } else { 0.0 };
            if a > 0.6 && sat > 0.25 && max > 0.25 {
                r += pr;
                g += pg;
                b += pb;
                k += 1.0;
            }
        }
    }
    if k < 1.0 {
        return (0.31, 0.27, 0.90); // indigo SoleOS
    }
    // un peu plus sombre, pour que le texte blanc se lise
    let f = 0.82;
    (r / k * f, g / k * f, b / k * f)
}

fn rectangle_arrondi(c: &cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    c.new_sub_path();
    c.arc(x + w - r, y + r, r, -std::f64::consts::FRAC_PI_2, 0.0);
    c.arc(x + w - r, y + h - r, r, 0.0, std::f64::consts::FRAC_PI_2);
    c.arc(x + r, y + h - r, r, std::f64::consts::FRAC_PI_2, std::f64::consts::PI);
    c.arc(x + r, y + r, r, std::f64::consts::PI, 1.5 * std::f64::consts::PI);
    c.close_path();
}

/// Page blanche à coin plié, logo du logiciel au centre, pastille avec l'extension
pub fn dessiner(logo: &Path, ext: Option<&str>, sortie: &Path) -> Result<(), String> {
    let t = TAILLE as f64;
    let surface = cairo::ImageSurface::create(cairo::Format::ARgb32, TAILLE, TAILLE).map_err(|e| e.to_string())?;
    let c = cairo::Context::new(&surface).map_err(|e| e.to_string())?;
    let (x0, y0, x1, y1, pli, r) = (t * 0.17, t * 0.06, t * 0.83, t * 0.94, t * 0.19, t * 0.045);

    // la page (coin haut droit coupé), décalée de (dx, dy) et agrandie de g pour l'ombre
    let page = |c: &cairo::Context, dx: f64, dy: f64, g: f64| {
        let (x0, y0, x1, y1) = (x0 - g + dx, y0 - g + dy, x1 + g + dx, y1 + g + dy);
        c.new_path();
        c.move_to(x0 + r, y0);
        c.line_to(x1 - pli, y0);
        c.line_to(x1, y0 + pli);
        c.line_to(x1, y1 - r);
        c.arc(x1 - r, y1 - r, r, 0.0, std::f64::consts::FRAC_PI_2);
        c.line_to(x0 + r, y1);
        c.arc(x0 + r, y1 - r, r, std::f64::consts::FRAC_PI_2, std::f64::consts::PI);
        c.line_to(x0, y0 + r);
        c.arc(x0 + r, y0 + r, r, std::f64::consts::PI, 1.5 * std::f64::consts::PI);
        c.close_path();
    };
    // ombre douce, de la forme de la page
    for i in (1..=6).rev() {
        let d = i as f64 * 1.4;
        c.set_source_rgba(0.0, 0.0, 0.0, 0.03);
        page(&c, 0.0, d * 0.7, d * 0.5);
        c.fill().map_err(|e| e.to_string())?;
    }
    page(&c, 0.0, 0.0, 0.0);
    let degrade = cairo::LinearGradient::new(0.0, y0, 0.0, y1);
    degrade.add_color_stop_rgb(0.0, 1.0, 1.0, 1.0);
    degrade.add_color_stop_rgb(1.0, 0.925, 0.94, 0.965);
    c.set_source(&degrade).map_err(|e| e.to_string())?;
    c.fill_preserve().map_err(|e| e.to_string())?;
    c.set_source_rgba(0.55, 0.6, 0.7, 0.55);
    c.set_line_width(2.0);
    c.stroke().map_err(|e| e.to_string())?;
    // le coin plié
    c.move_to(x1 - pli, y0);
    c.line_to(x1 - pli, y0 + pli - r * 0.6);
    c.curve_to(x1 - pli, y0 + pli, x1 - pli, y0 + pli, x1 - pli + r * 0.6, y0 + pli);
    c.line_to(x1, y0 + pli);
    c.close_path();
    let coin = cairo::LinearGradient::new(x1 - pli, y0 + pli, x1 - pli * 0.5, y0 + pli * 0.5);
    coin.add_color_stop_rgb(0.0, 0.80, 0.83, 0.89);
    coin.add_color_stop_rgb(1.0, 0.93, 0.95, 0.98);
    c.set_source(&coin).map_err(|e| e.to_string())?;
    c.fill_preserve().map_err(|e| e.to_string())?;
    c.set_source_rgba(0.55, 0.6, 0.7, 0.55);
    c.stroke().map_err(|e| e.to_string())?;

    // le logo du logiciel
    let cote = (t * 0.46) as i32;
    let logo = gdk_pixbuf::Pixbuf::from_file_at_scale(logo, cote, cote, true).map_err(|e| e.to_string())?;
    let (lx, ly) = ((t - logo.width() as f64) / 2.0, t * 0.47 - logo.height() as f64 / 2.0 - if ext.is_some() { t * 0.03 } else { -t * 0.02 });
    c.set_source_pixbuf(&logo, lx, ly);
    c.paint().map_err(|e| e.to_string())?;

    // pastille avec l'extension, à la couleur du logiciel
    if let Some(e) = ext {
        let (pr, pg, pb) = couleur_dominante(&logo);
        c.select_font_face("Inter", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
        c.set_font_size(t * 0.085);
        let m = c.text_extents(e).map_err(|e| e.to_string())?;
        let (pw, ph) = (m.x_advance() + t * 0.09, t * 0.13);
        let (px, py) = ((t - pw) / 2.0, y1 - ph - t * 0.07);
        rectangle_arrondi(&c, px, py, pw, ph, ph / 2.0);
        c.set_source_rgb(pr, pg, pb);
        c.fill().map_err(|e| e.to_string())?;
        c.set_source_rgb(1.0, 1.0, 1.0);
        c.move_to(px + (pw - m.x_advance()) / 2.0, py + ph / 2.0 - m.y_bearing() - m.height() / 2.0);
        c.show_text(e).map_err(|e| e.to_string())?;
    }
    drop(c);
    surface.flush();

    // cairo (BGRA prémultiplié) → texture GDK → PNG
    let stride = surface.stride() as usize;
    let donnees = surface.take_data().map_err(|e| e.to_string())?.to_vec();
    let texture = gdk::MemoryTexture::new(
        TAILLE,
        TAILLE,
        gdk::MemoryFormat::B8g8r8a8Premultiplied,
        &gtk::glib::Bytes::from_owned(donnees),
        stride,
    );
    if let Some(d) = sortie.parent() {
        fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    texture.save_to_png(sortie).map_err(|e| e.to_string())
}

/// Dossier des icônes de types le plus grand d'un thème (« 128x128/mimetypes » pour Papirus)
pub fn dossier_types_du_theme(index: &str) -> Option<String> {
    let mut meilleur: Option<(i64, String)> = None;
    let (mut nom, mut contexte, mut taille, mut echelle) = (String::new(), String::new(), 0i64, 1i64);
    let mut fin = |nom: &str, contexte: &str, taille: i64, echelle: i64| {
        if contexte == "MimeTypes" && taille > 0 {
            // à taille égale, on préfère le dossier sans « @2x »
            let note = taille * echelle * 10 - echelle;
            if meilleur.as_ref().is_none_or(|(n, _)| note > *n) {
                meilleur = Some((note, nom.to_string()));
            }
        }
    };
    for l in index.lines().map(str::trim) {
        if let Some(n) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            fin(&nom, &contexte, taille, echelle);
            (nom, contexte, taille, echelle) = (n.to_string(), String::new(), 0, 1);
        } else if let Some(v) = l.strip_prefix("Context=") {
            contexte = v.trim().to_string();
        } else if let Some(v) = l.strip_prefix("Size=") {
            taille = v.trim().parse().unwrap_or(0);
        } else if let Some(v) = l.strip_prefix("Scale=") {
            echelle = v.trim().parse().unwrap_or(1);
        }
    }
    fin(&nom, &contexte, taille, echelle);
    meilleur.map(|(_, n)| n)
}

/// Thème d'icônes en service (Papirus dans SoleOS)
fn theme_icones() -> Option<String> {
    let sortie = std::process::Command::new("gsettings").args(["get", "org.gnome.desktop.interface", "icon-theme"]).output();
    if let Ok(o) = sortie {
        let t = String::from_utf8_lossy(&o.stdout).trim().trim_matches('\'').to_string();
        if o.status.success() && !t.is_empty() {
            return Some(t);
        }
    }
    let maison = crate::applis::maison();
    [maison.join(".config/gtk-4.0/settings.ini"), maison.join(".config/gtk-3.0/settings.ini"), "/etc/gtk-4.0/settings.ini".into(), "/etc/gtk-3.0/settings.ini".into()]
        .iter()
        .filter_map(|f| fs::read_to_string(f).ok())
        .find_map(|t| t.lines().find_map(|l| l.trim().strip_prefix("gtk-icon-theme-name=").map(|v| v.trim().to_string())))
}

/// Où ranger les icônes : le thème en service d'abord (GTK y cherche avant « hicolor », où
/// l'icône d'origine du type l'emporterait), puis « hicolor » pour les autres thèmes
fn dossiers_icones(maison: &Path) -> Vec<PathBuf> {
    let base = maison.join(".local/share/icons");
    let mut d = Vec::new();
    if let Some(t) = theme_icones().filter(|t| t != "hicolor" && !t.contains('/')) {
        let index = [base.join(&t).join("index.theme"), Path::new("/usr/share/icons").join(&t).join("index.theme")]
            .iter()
            .find_map(|f| fs::read_to_string(f).ok());
        if let Some(sous) = index.as_deref().and_then(dossier_types_du_theme) {
            d.push(base.join(&t).join(sous));
        }
    }
    d.push(base.join("hicolor/256x256/mimetypes"));
    d
}

/// Met les icônes à jour d'après les choix de l'utilisateur ; renvoie les types traités
pub fn mettre_a_jour(maison: &Path) -> Vec<String> {
    // Lanceurs de l'espace Debian d'abord (nom et icône), utilisés ci-dessous
    crate::applis::reparer_lanceurs();
    let utilisateur = fs::read_to_string(maison.join(".config/mimeapps.list")).unwrap_or_default();
    let systeme = ["/etc/xdg/mimeapps.list", "/usr/share/applications/mimeapps.list"]
        .iter()
        .filter_map(|f| fs::read_to_string(f).ok())
        .collect::<Vec<_>>()
        .join("\n");
    let globs = fs::read_to_string("/usr/share/mime/globs2").unwrap_or_default();
    let dossiers = dossiers_icones(maison);

    let mut faits = Vec::new();
    for (type_mime, lanceur) in choix_utilisateur(&utilisateur, &systeme) {
        let Some(logo) = icone_logiciel(maison, &lanceur) else { continue };
        let nom = format!("{}.png", nom_icone(&type_mime));
        let premier = dossiers[0].join(&nom);
        match dessiner(&logo, extension(&globs, &type_mime).as_deref(), &premier) {
            Ok(()) => {
                for d in &dossiers[1..] {
                    let _ = fs::create_dir_all(d);
                    let _ = fs::copy(&premier, d.join(&nom));
                }
                faits.push(type_mime)
            }
            Err(e) => eprintln!("icônes des types : {type_mime} : {e}"),
        }
    }
    // icônes des types rendus à leur logiciel d'origine : retirées
    let gardees: Vec<String> = faits.iter().map(|t| format!("{}.png", nom_icone(t))).collect();
    for dossier in &dossiers {
        let Ok(liste) = fs::read_dir(dossier) else { continue };
        for f in liste.flatten() {
            let n = f.file_name().to_string_lossy().to_string();
            if n.starts_with(PREFIXE) && !gardees.contains(&n) {
                let _ = fs::remove_file(f.path());
            }
        }
    }
    // déclaration dans la base des types de l'utilisateur (seulement si elle change)
    let mime = maison.join(".local/share/mime");
    let xml = mime.join("packages/soleos-icones.xml");
    let nouveau = (!faits.is_empty()).then(|| xml_mime(&faits));
    let ancien = fs::read_to_string(&xml).ok();
    if nouveau != ancien {
        match &nouveau {
            Some(x) => {
                let _ = fs::create_dir_all(mime.join("packages"));
                let _ = fs::write(&xml, x);
            }
            None => {
                let _ = fs::remove_file(&xml);
            }
        }
        let _ = std::process::Command::new("update-mime-database").arg(&mime).status();
        // le gestionnaire de fichiers relit les icônes en voyant les dossiers changer
        for d in &dossiers {
            if let Some(theme) = d.parent().and_then(Path::parent) {
                let _ = std::process::Command::new("touch").arg(theme).status();
            }
        }
    }
    faits
}

#[cfg(test)]
mod tests {
    use super::*;

    const SYS: &str = "[Default Applications]\napplication/pdf=org.gnome.Evince.desktop\ntext/plain=com.github.nickvergessen.NotepadNext.desktop;\n";

    #[test]
    fn seulement_les_choix_de_l_utilisateur() {
        let u = "[Added Associations]\napplication/vnd.comicbook-rar=foo.desktop;\n[Default Applications]\n\
                 application/vnd.comicbook-rar=net.sf.acbr.desktop;org.gnome.Evince.desktop;\n\
                 application/pdf=org.gnome.Evince.desktop\n\
                 text/plain=org.gnome.TextEditor.desktop\n\
                 x-scheme-handler/http=chromium.desktop\ninode/directory=nautilus.desktop\n";
        let c = choix_utilisateur(u, SYS);
        assert_eq!(c.get("application/vnd.comicbook-rar").map(String::as_str), Some("net.sf.acbr.desktop"));
        assert_eq!(c.get("text/plain").map(String::as_str), Some("org.gnome.TextEditor.desktop"));
        assert!(!c.contains_key("application/pdf"), "même logiciel que SoleOS : icône d'origine");
        assert!(!c.contains_key("x-scheme-handler/http"));
        assert!(!c.contains_key("inode/directory"));
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn dossier_du_theme() {
        let papirus = "[Icon Theme]\nName=Papirus\nDirectories=16x16/mimetypes,64x64@2x/mimetypes,128x128/mimetypes,128x128/apps\n\n\
                       [16x16/mimetypes]\nContext=MimeTypes\nSize=16\nType=Fixed\n\n\
                       [64x64@2x/mimetypes]\nContext=MimeTypes\nSize=64\nScale=2\nType=Fixed\n\n\
                       [128x128/mimetypes]\nContext=MimeTypes\nSize=128\nType=Fixed\n\n\
                       [128x128/apps]\nContext=Applications\nSize=256\nType=Fixed\n";
        assert_eq!(dossier_types_du_theme(papirus).as_deref(), Some("128x128/mimetypes"));
        assert_eq!(dossier_types_du_theme("[Icon Theme]\nName=Vide\n"), None);
    }

    #[test]
    fn noms_et_extensions() {
        assert_eq!(nom_icone("application/vnd.comicbook+zip"), "soleos-type-application-vnd.comicbook-zip");
        let g = "50:application/vnd.comicbook-rar:*.cbr\n50:application/x-cbr:*.cbr\n50:text/plain:*.txt\n10:text/plain:*,v\n";
        assert_eq!(extension(g, "application/vnd.comicbook-rar").as_deref(), Some("CBR"));
        assert_eq!(extension(g, "text/plain").as_deref(), Some("TXT"));
        assert_eq!(extension(g, "image/x-rien"), None);
        let x = xml_mime(&["application/vnd.comicbook-rar".into()]);
        assert!(x.contains("<mime-type type=\"application/vnd.comicbook-rar\"><icon name=\"soleos-type-application-vnd.comicbook-rar\"/>"));
    }
}
