//! © 2026 GDH – créé par Giuseppe D'Arco – SPDX-License-Identifier: LicenseRef-SoleOS (licence non commerciale, voir LICENSE)
//!
//! (v1.3) Petite app « Sauvegarde » (barre magique, entre Réglages et la Corbeille) :
//! l'état en une phrase et une couleur, deux gros boutons « Sauvegarder » et « Restaurer »
//! (frise du temps : les fichiers tels qu'ils étaient à chaque sauvegarde, repris sans jamais
//! écraser l'actuel), et « Destination et fréquence » (destination, sauvegarde automatique).

use std::path::{Path, PathBuf};
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::sauvegarde as sv;
use crate::tr::{tr, trv};

pub const STYLE: &str = r#"
window.sauvegarde { background-color: #0E1426; color: #f2f4f8; }
.sv-etat { border-radius: 12px; padding: 14px 16px; border: 1px solid #2f8f5b; background-color: #123a2a; }
.sv-etat.orange { border-color: #c77d12; background-color: #3a2a10; }
.sv-etat .sv-phrase { font-weight: 600; font-size: 15px; }
.sv-gros { border-radius: 14px; padding: 18px 10px; font-size: 16px; font-weight: 600; min-height: 120px; }
.sv-gros.principal { background-color: #ffc23d; color: #2a1d00; }
.sv-gros.secondaire { background-color: #1c2647; color: #f2f4f8; border: 1px solid #33406a; }
.sv-gros .sv-sous { font-weight: 400; font-size: 12px; }
.sv-lien { color: #9aa6c4; background: none; border: none; box-shadow: none; padding: 4px 0; }
.sv-lien:hover { color: #ffc23d; }
button.sv-reprendre { color: #ffc23d; background-image: none; background-color: transparent; border: 1px solid #5a4a1c; border-radius: 8px; padding: 2px 10px; box-shadow: none; }
.sv-reglages { background-color: #141c36; border: 1px solid #26304f; border-radius: 14px; padding: 14px 16px; }
button.sv-ou { border-radius: 12px; padding: 10px 14px; background-image: none; background-color: #141c36; border: 1px solid #26304f; box-shadow: none; }
button.sv-ou:hover { border-color: #ffc23d; }
.sv-fleche { font-size: 20px; color: #9aa6c4; }
.sv-dest-nom { font-weight: 600; font-size: 14px; }
.sv-alerte { color: #ffb347; font-size: 12px; background-color: #3a2a10; border-radius: 8px; padding: 8px 10px; }
button.sv-pilule { border-radius: 16px; padding: 4px 16px; background-image: none; background-color: #1c2647; border: 1px solid #3a4a7a; box-shadow: none; }
button.sv-pilule:hover { background-color: #26335e; border-color: #ffc23d; }
.sv-reglages separator { background-color: #26304f; min-height: 1px; margin: 4px 0; }
button.sv-puce { border-radius: 14px; padding: 4px 12px; background-image: none; background-color: #1c2647; color: #f2f4f8; border: 1px solid #33406a; box-shadow: none; }
button.sv-puce:checked { background-image: none; background-color: #ffc23d; color: #2a1d00; border-color: #ffc23d; }
button.sv-puce:checked label { color: #2a1d00; }
button.sv-gros.principal label { color: #2a1d00; }
.sv-liste { background-color: #141c36; border-radius: 10px; }
.sv-liste row { padding: 4px 8px; }
.sv-info { color: #9aa6c4; font-size: 12px; }
progressbar.sv-avance trough { min-height: 8px; border-radius: 4px; background-color: #26304f; }
progressbar.sv-avance progress { min-height: 8px; border-radius: 4px; background-color: #ffc23d; }
"#;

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

fn gros_bouton(icone: &str, titre: &str, sous: &str, classe: &str) -> gtk::Button {
    let boite = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let image = crate::icones::image(icone, 40);
    boite.append(&image);
    let t = gtk::Label::new(Some(titre));
    boite.append(&t);
    let s = gtk::Label::new(Some(sous));
    s.add_css_class("sv-sous");
    boite.append(&s);
    boite.set_valign(gtk::Align::Center);
    let b = gtk::Button::builder().child(&boite).hexpand(true).build();
    b.add_css_class("sv-gros");
    b.add_css_class(classe);
    b
}

struct App {
    fenetre: gtk::ApplicationWindow,
    pile: gtk::Stack,
    etat: gtk::Box,
    phrase: gtk::Label,
    avance: gtk::ProgressBar,
    info: gtk::Label,
    sauver: gtk::Button,
    reglages: gtk::Box,
    // Restaurer
    puces: gtk::FlowBox,
    chemin: gtk::Label,
    liste: gtk::ListBox,
    choix: std::cell::RefCell<Option<(String, bool)>>,
    fichiers: std::cell::RefCell<Vec<sv::FichierSauve>>,
    dossier: std::cell::RefCell<PathBuf>,
    message: gtk::Label,
}

impl App {
    fn maj_etat(&self) {
        let (abri, phrase) = sv::etat();
        self.phrase.set_label(&phrase);
        if abri {
            self.etat.remove_css_class("orange");
        } else {
            self.etat.add_css_class("orange");
        }
    }

    fn sauvegarder(self: &Rc<Self>) {
        if sv::destination().is_none() {
            self.info.set_label(&tr("Choisissez d'abord une destination."));
            self.reglages.set_visible(true);
            return;
        }
        self.sauver.set_sensitive(false);
        self.avance.set_fraction(0.0);
        self.avance.set_visible(true);
        self.info.set_label(&tr("Sauvegarde en cours… vous pouvez continuer à travailler."));
        let (envoi, reception) = async_channel::unbounded::<Result<f64, Result<(), String>>>();
        std::thread::spawn(move || {
            let e2 = envoi.clone();
            let r = sv::sauvegarder_avec(move |p| {
                let _ = e2.send_blocking(Ok(p));
            });
            let _ = envoi.send_blocking(Err(r));
        });
        let moi = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            while let Ok(m) = reception.recv().await {
                let Some(a) = moi.upgrade() else { return };
                match m {
                    Ok(p) => {
                        a.avance.set_fraction(p);
                        a.info.set_label(&trv("Sauvegarde en cours… {p} % · vous pouvez continuer à travailler", &[("p", &format!("{}", (p * 100.0).round() as i32))]));
                    }
                    Err(r) => {
                        a.sauver.set_sensitive(true);
                        a.avance.set_visible(false);
                        a.info.set_label(&match r {
                            Ok(()) => tr("Sauvegarde terminée."),
                            Err(e) => trv("La sauvegarde n'a pas pu se faire : {e}", &[("e", &e)]),
                        });
                        a.maj_etat();
                        return;
                    }
                }
            }
        });
    }

    fn remplir_reglages(self: &Rc<Self>) {
        let r = &self.reglages;
        while let Some(e) = r.first_child() {
            r.remove(&e);
        }
        // Destination : icône, nom en gras, chemin en petit, bouton à droite
        let ligne_d = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        ligne_d.append(&crate::icones::image("r-disque", 36));
        let textes = gtk::Box::new(gtk::Orientation::Vertical, 2);
        textes.set_hexpand(true);
        textes.set_valign(gtk::Align::Center);
        let dest = sv::destination();
        match &dest {
            Some(d) => {
                let nom = d.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| d.to_string_lossy().to_string());
                textes.append(&texte(&nom, "sv-dest-nom"));
                if d.is_dir() {
                    textes.append(&texte(&d.to_string_lossy(), "sv-info"));
                } else {
                    // (v1.3) Destination absente : on le dit simplement
                    textes.append(&texte(&tr("Pas branchée en ce moment : branchez-la pour sauvegarder."), "sv-info"));
                }
            }
            None => {
                textes.append(&texte(&tr("Aucune destination choisie."), "sv-dest-nom"));
                textes.append(&texte(&tr("Une clé USB, un disque externe ou un dossier du NAS."), "sv-info"));
            }
        }
        ligne_d.append(&textes);
        let choisir = gtk::Button::with_label(&if dest.is_some() { tr("Changer…") } else { tr("Choisir…") });
        choisir.add_css_class("sv-pilule");
        choisir.set_valign(gtk::Align::Center);
        ligne_d.append(&choisir);
        r.append(&ligne_d);
        // La clé d'installation de SoleOS n'est pas un bon endroit : une nouvelle version l'efface
        if dest.as_deref().is_some_and(sv::est_cle_soleos) {
            r.append(&texte(&tr("⚠  C'est la clé d'installation de SoleOS : si vous y copiez une nouvelle version, la sauvegarde sera effacée. Choisissez plutôt une autre clé ou un disque."), "sv-alerte"));
        }
        r.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        // Chaque semaine
        let ligne = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        ligne.append(&crate::icones::image("r-calendrier", 36));
        let t = gtk::Box::new(gtk::Orientation::Vertical, 2);
        t.set_hexpand(true);
        t.set_valign(gtk::Align::Center);
        t.append(&texte(&tr("Chaque semaine, automatiquement"), "sv-dest-nom"));
        t.append(&texte(&tr("Quand la destination est branchée. Rien à faire."), "sv-info"));
        ligne.append(&t);
        let auto = gtk::Switch::new();
        auto.set_valign(gtk::Align::Center);
        auto.set_active(sv::automatique());
        auto.connect_state_set(|_, oui| {
            sv::choisir_automatique(oui);
            glib::Propagation::Proceed
        });
        ligne.append(&auto);
        r.append(&ligne);
        let moi = Rc::downgrade(self);
        choisir.connect_clicked(move |b| {
            let dialogue = gtk::FileChooserNative::new(
                Some(&tr("Où ranger la sauvegarde ?")),
                b.root().and_downcast::<gtk::Window>().as_ref(),
                gtk::FileChooserAction::SelectFolder,
                Some(&tr("Choisir")),
                Some(&tr("Annuler")),
            );
            let moi = moi.clone();
            dialogue.connect_response(move |d, rep| {
                if rep == gtk::ResponseType::Accept {
                    if let Some(chemin) = d.file().and_then(|f| f.path()) {
                        sv::choisir_destination(&chemin);
                        if let Some(a) = moi.upgrade() {
                            a.remplir_reglages();
                            a.maj_etat();
                            a.info.set_label(&tr("Destination enregistrée."));
                        }
                    }
                }
                d.destroy();
            });
            dialogue.show();
            std::mem::forget(dialogue);
        });
    }

    // ----- Restaurer -----

    fn ouvrir_restaurer(self: &Rc<Self>) {
        while let Some(e) = self.puces.first_child() {
            self.puces.remove(&e);
        }
        self.message.set_label("");
        let dates = sv::dates();
        if dates.is_empty() || sv::disponible().is_none() {
            self.vider_liste();
            self.chemin.set_label("");
            self.message.set_label(&if sv::destination().is_none() {
                tr("Aucune destination choisie.")
            } else if sv::disponible().is_none() {
                tr("La destination n'est pas disponible (clé débranchée ou NAS non ouvert ?).")
            } else {
                tr("Aucune sauvegarde pour l'instant.")
            });
            self.pile.set_visible_child_name("restaurer");
            return;
        }
        let maintenant = glib::DateTime::now_local().expect("heure");
        let mut premier: Option<gtk::ToggleButton> = None;
        for (i, d) in dates.iter().enumerate() {
            // Plusieurs sauvegardes le même jour : l'heure en plus (« Aujourd'hui 21:13 »)
            let meme_jour = dates.iter().filter(|x| x.get(0..10) == d.get(0..10)).count() > 1;
            let mut etiquette = sv::date_lisible(d, &maintenant);
            if meme_jour {
                etiquette = format!("{etiquette} {}:{}", d.get(11..13).unwrap_or(""), d.get(13..15).unwrap_or(""));
            }
            let p = gtk::ToggleButton::with_label(&etiquette);
            p.add_css_class("sv-puce");
            p.set_tooltip_text(Some(d));
            if let Some(g) = &premier {
                p.set_group(Some(g));
            }
            let (moi, date, recente) = (Rc::downgrade(self), d.clone(), i == 0);
            p.connect_toggled(move |b| {
                if b.is_active() {
                    if let Some(a) = moi.upgrade() {
                        a.choisir_date(&date, recente);
                    }
                }
            });
            self.puces.insert(&p, -1);
            if premier.is_none() {
                premier = Some(p);
            }
        }
        self.pile.set_visible_child_name("restaurer");
        if let Some(p) = premier {
            p.set_active(true);
        }
    }

    fn vider_liste(&self) {
        while let Some(e) = self.liste.first_child() {
            self.liste.remove(&e);
        }
    }

    fn choisir_date(self: &Rc<Self>, date: &str, recente: bool) {
        *self.choix.borrow_mut() = Some((date.to_string(), recente));
        *self.dossier.borrow_mut() = PathBuf::new();
        self.vider_liste();
        self.chemin.set_label(&tr("Lecture de la sauvegarde…"));
        let (d, moi) = (date.to_string(), Rc::downgrade(self));
        crate::wifi::en_fond(
            move || sv::destination().map(|x| sv::fichiers_au(&x.join(sv::DOSSIER), &d, recente)).unwrap_or_default(),
            move |v| {
                if let Some(a) = moi.upgrade() {
                    *a.fichiers.borrow_mut() = v;
                    a.afficher_dossier();
                }
            },
        );
    }

    /// Contenu du dossier en cours, à la date choisie (dossiers d'abord)
    fn afficher_dossier(self: &Rc<Self>) {
        self.vider_liste();
        let dossier = self.dossier.borrow().clone();
        self.chemin.set_label(&if dossier.as_os_str().is_empty() { tr("Vos fichiers tels qu'ils étaient :") } else { dossier.to_string_lossy().to_string() });
        let mut dossiers: Vec<String> = Vec::new();
        let mut fichiers: Vec<sv::FichierSauve> = Vec::new();
        for f in self.fichiers.borrow().iter() {
            let Ok(reste) = f.rel.strip_prefix(&dossier) else { continue };
            let mut c = reste.components();
            let Some(premier) = c.next() else { continue };
            if c.next().is_some() {
                let n = premier.as_os_str().to_string_lossy().to_string();
                if !dossiers.contains(&n) {
                    dossiers.push(n);
                }
            } else {
                fichiers.push(f.clone());
            }
        }
        dossiers.sort_by_key(|n| n.to_lowercase());
        if !dossier.as_os_str().is_empty() {
            let haut = gtk::Button::with_label(&tr("‹ Dossier parent"));
            haut.add_css_class("sv-lien");
            haut.set_halign(gtk::Align::Start);
            let moi = Rc::downgrade(self);
            haut.connect_clicked(move |_| {
                if let Some(a) = moi.upgrade() {
                    let parent = a.dossier.borrow().parent().map(Path::to_path_buf).unwrap_or_default();
                    *a.dossier.borrow_mut() = parent;
                    a.afficher_dossier();
                }
            });
            self.liste.append(&haut);
        }
        for n in dossiers {
            let b = gtk::Button::new();
            let l = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            l.append(&gtk::Image::from_icon_name("folder"));
            l.append(&gtk::Label::new(Some(&n)));
            b.set_child(Some(&l));
            b.add_css_class("flat");
            let (moi, n2) = (Rc::downgrade(self), n.clone());
            b.connect_clicked(move |_| {
                if let Some(a) = moi.upgrade() {
                    let d = a.dossier.borrow().join(&n2);
                    *a.dossier.borrow_mut() = d;
                    a.afficher_dossier();
                }
            });
            self.liste.append(&b);
        }
        // Une longue liste reste fluide : 500 fichiers au plus par dossier
        let total = fichiers.len();
        for f in fichiers.into_iter().take(500) {
            let l = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            l.append(&gtk::Image::from_icon_name("text-x-generic"));
            let nom = gtk::Label::new(f.rel.file_name().map(|n| n.to_string_lossy().to_string()).as_deref());
            nom.set_hexpand(true);
            nom.set_xalign(0.0);
            nom.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
            l.append(&nom);
            let reprendre = gtk::Button::with_label(&tr("Reprendre"));
            reprendre.add_css_class("sv-reprendre");
            let moi = Rc::downgrade(self);
            reprendre.connect_clicked(move |_| {
                if let Some(a) = moi.upgrade() {
                    a.reprendre(&f);
                }
            });
            l.append(&reprendre);
            self.liste.append(&l);
        }
        if total > 500 {
            self.liste.append(&texte(&trv("… et {n} autres fichiers (ouvrez la sauvegarde dans Fichiers pour tout voir).", &[("n", &(total - 500).to_string())]), "sv-info"));
        }
    }

    fn reprendre(&self, f: &sv::FichierSauve) {
        let etiquette = match self.choix.borrow().as_ref() {
            Some((d, _)) => sv::date_lisible(d, &glib::DateTime::now_local().expect("heure")).to_lowercase(),
            None => tr("sauvegarde"),
        };
        self.message.set_label(&match sv::reprendre(f, &etiquette) {
            Ok(p) => trv("Repris : {f}", &[("f", &p.to_string_lossy())]),
            Err(e) => trv("Échec : {e}", &[("e", &e)]),
        });
    }
}

pub fn lancer() -> glib::ExitCode {
    let app = gtk::Application::builder().application_id("fr.soleos.Sauvegarde").build();
    app.connect_startup(|_| {
        crate::theme::charger();
        let style = gtk::CssProvider::new();
        #[allow(deprecated)]
        style.load_from_data(&format!("{}\n{}\n{STYLE}", crate::STYLE, crate::STYLE_V12));
        if let Some(ecran) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(&ecran, &style, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        }
    });
    app.connect_activate(|app| {
        if let Some(f) = app.active_window() {
            f.present();
            return;
        }
        let fenetre = gtk::ApplicationWindow::builder().application(app).title(tr("Sauvegarde")).icon_name("soleos-sauvegarde").default_width(640).default_height(540).build();
        fenetre.add_css_class("sauvegarde");
        fenetre.add_css_class("soleos");
        let pile = gtk::Stack::new();
        pile.set_transition_type(gtk::StackTransitionType::SlideLeftRight);

        // Accueil de l'app
        let page = gtk::Box::new(gtk::Orientation::Vertical, 14);
        page.set_margin_top(20);
        page.set_margin_bottom(20);
        page.set_margin_start(22);
        page.set_margin_end(22);
        let etat = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        etat.add_css_class("sv-etat");
        let phrase = texte("", "sv-phrase");
        phrase.set_hexpand(true);
        etat.append(&phrase);
        page.append(&etat);
        let boutons = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        boutons.set_homogeneous(true);
        let sauver = gros_bouton("r-sauvegarde", &tr("Sauvegarder"), &tr("maintenant"), "principal");
        let restaurer = gros_bouton("sauvegarde", &tr("Restaurer"), &tr("reprendre un fichier"), "secondaire");
        boutons.append(&sauver);
        boutons.append(&restaurer);
        page.append(&boutons);
        let avance = gtk::ProgressBar::new();
        avance.add_css_class("sv-avance");
        avance.set_visible(false);
        page.append(&avance);
        let info = texte("", "sv-info");
        page.append(&info);
        // « Destination et fréquence » : une ligne avec icône et flèche, qui déplie les réglages
        let ou = gtk::Button::new();
        let ligne_ou = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        ligne_ou.append(&crate::icones::image("r-reglages", 22));
        let t_ou = gtk::Label::new(Some(&tr("Destination et fréquence")));
        t_ou.set_hexpand(true);
        t_ou.set_xalign(0.0);
        ligne_ou.append(&t_ou);
        let fleche = gtk::Label::new(Some("›"));
        fleche.add_css_class("sv-fleche");
        ligne_ou.append(&fleche);
        ou.set_child(Some(&ligne_ou));
        ou.add_css_class("sv-ou");
        page.append(&ou);
        let reglages = gtk::Box::new(gtk::Orientation::Vertical, 10);
        reglages.add_css_class("sv-reglages");
        reglages.set_visible(false);
        page.append(&reglages);
        let explication = texte(&tr("Vos Documents, Images, Musique, Vidéos, Téléchargements et Bureau sont copiés sur une clé USB, un disque ou un dossier du NAS. Rien n'est jamais effacé dans la sauvegarde, et les anciennes versions de vos fichiers sont gardées 3 mois."), "sv-info");
        page.append(&explication);
        pile.add_named(&page, Some("accueil"));

        // Restaurer
        let page_r = gtk::Box::new(gtk::Orientation::Vertical, 10);
        page_r.set_margin_top(16);
        page_r.set_margin_bottom(16);
        page_r.set_margin_start(22);
        page_r.set_margin_end(22);
        let retour = gtk::Button::with_label(&tr("‹ Retour"));
        retour.add_css_class("sv-lien");
        retour.set_halign(gtk::Align::Start);
        page_r.append(&retour);
        let puces = gtk::FlowBox::new();
        puces.set_selection_mode(gtk::SelectionMode::None);
        puces.set_max_children_per_line(6);
        puces.set_column_spacing(6);
        puces.set_row_spacing(6);
        page_r.append(&puces);
        let chemin = texte("", "sv-info");
        page_r.append(&chemin);
        let liste = gtk::ListBox::new();
        liste.add_css_class("sv-liste");
        liste.set_selection_mode(gtk::SelectionMode::None);
        let defil = gtk::ScrolledWindow::builder().child(&liste).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).build();
        page_r.append(&defil);
        let message = texte("", "sv-info");
        page_r.append(&message);
        page_r.append(&texte(&tr("« Reprendre » remet le fichier dans votre dossier ; s'il y est déjà, la copie porte la date, par exemple « Devis (hier).docx »."), "sv-info"));
        pile.add_named(&page_r, Some("restaurer"));

        fenetre.set_child(Some(&pile));
        let a = Rc::new(App {
            fenetre: fenetre.clone(),
            pile: pile.clone(),
            etat,
            phrase,
            avance,
            info,
            sauver: sauver.clone(),
            reglages: reglages.clone(),
            puces,
            chemin,
            liste,
            choix: Default::default(),
            fichiers: Default::default(),
            dossier: Default::default(),
            message,
        });
        a.maj_etat();
        a.remplir_reglages();
        if sv::destination().is_none() {
            reglages.set_visible(true);
        }
        if sv::en_cours() {
            a.info.set_label(&tr("Une sauvegarde est déjà en cours."));
        }
        {
            let a2 = a.clone();
            sauver.connect_clicked(move |_| a2.sauvegarder());
        }
        {
            let a2 = a.clone();
            restaurer.connect_clicked(move |_| a2.ouvrir_restaurer());
        }
        {
            let (r, f) = (reglages.clone(), fleche.clone());
            f.set_label(if r.is_visible() { "⌄" } else { "›" });
            ou.connect_clicked(move |_| {
                r.set_visible(!r.is_visible());
                f.set_label(if r.is_visible() { "⌄" } else { "›" });
            });
        }
        {
            let p = pile.clone();
            retour.connect_clicked(move |_| p.set_visible_child_name("accueil"));
        }
        let touches = gtk::EventControllerKey::new();
        let fk = fenetre.clone();
        touches.connect_key_pressed(move |_, touche, _, _| {
            if touche == gdk::Key::Escape {
                fk.close();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        fenetre.add_controller(touches);
        let garde = std::cell::RefCell::new(Some(a));
        fenetre.connect_close_request(move |_| {
            // Sauvegarde en cours : elle continue (fenêtre cachée) jusqu'à la fin
            if garde.borrow().as_ref().is_some_and(|a| !a.sauver.is_sensitive()) {
                if let Some(a) = garde.borrow().as_ref() {
                    a.fenetre.set_visible(false);
                    let app = a.fenetre.application();
                    let s = a.sauver.clone();
                    glib::timeout_add_seconds_local(2, move || {
                        if s.is_sensitive() {
                            if let Some(app) = &app {
                                app.quit();
                            }
                            return glib::ControlFlow::Break;
                        }
                        glib::ControlFlow::Continue
                    });
                }
                return glib::Propagation::Stop;
            }
            garde.borrow_mut().take();
            glib::Propagation::Proceed
        });
        fenetre.present();
    });
    app.run_with_args(&["soleos-accueil"])
}
