//! (v1.2) Petite fenêtre de choix au-dessus de tout (même style que « Renommer ») :
//! un titre, un texte, des boutons. Échap ferme sans rien faire.

use crate::tr::tr;
use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use std::rc::Rc;

/// Un bouton : texte, style (« principal », « secondaire », « danger ») et action
pub struct Choix {
    pub texte: String,
    pub style: &'static str,
    pub action: Box<dyn Fn()>,
}

pub fn choisir(app: &gtk::Application, titre: &str, texte: &str, choix: Vec<Choix>) {
    choisir_avec(app, titre, texte, choix, true);
}

/// (v1.3) Comme `choisir`, sans le bouton « Annuler » si `annuler` est faux
pub fn choisir_avec(app: &gtk::Application, titre: &str, texte: &str, choix: Vec<Choix>, annuler_visible: bool) {
    use gtk4_layer_shell::{KeyboardMode, Layer, LayerShell};
    let f = gtk::Window::builder().application(app).decorated(false).title(titre).build();
    f.add_css_class("fenetre-bas");
    f.add_css_class("soleos");
    f.init_layer_shell();
    f.set_layer(Layer::Overlay);
    f.set_namespace(Some("soleos-choix"));
    f.set_keyboard_mode(KeyboardMode::Exclusive);
    let carte = gtk::Box::new(gtk::Orientation::Vertical, 12);
    carte.add_css_class("carte-renommer");
    let t = gtk::Label::new(Some(titre));
    t.add_css_class("titre-menu");
    t.set_xalign(0.0);
    carte.append(&t);
    let l = gtk::Label::new(Some(texte));
    l.set_xalign(0.0);
    l.set_wrap(true);
    l.set_max_width_chars(46);
    carte.append(&l);
    let rangee = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    rangee.set_halign(gtk::Align::End);
    let annuler = gtk::Button::with_label(&tr("Annuler"));
    annuler.add_css_class("secondaire");
    if annuler_visible {
        rangee.append(&annuler);
    }
    for c in choix {
        let b = gtk::Button::with_label(&c.texte);
        b.add_css_class(c.style);
        let action = Rc::new(c.action);
        let f2 = f.clone();
        b.connect_clicked(move |_| {
            f2.destroy();
            action();
        });
        rangee.append(&b);
    }
    carte.append(&rangee);
    f.set_child(Some(&carte));
    let f2 = f.clone();
    annuler.connect_clicked(move |_| f2.destroy());
    let touches = gtk::EventControllerKey::new();
    let f2 = f.clone();
    touches.connect_key_pressed(move |_, t, _, _| {
        if t == gdk::Key::Escape {
            f2.destroy();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    f.add_controller(touches);
    f.present();
}

/// (v1.3) Alerte de sécurité : bandeau orange avec un bouclier, surtitre, titre ; le nom du
/// programme (entre « ») mis en avant dans sa carte ; boutons en pilules
pub fn choisir_alerte(app: &gtk::Application, surtitre: &str, titre: &str, texte: &str, choix: Vec<Choix>) {
    use gtk4_layer_shell::{KeyboardMode, Layer, LayerShell};
    let f = gtk::Window::builder().application(app).decorated(false).title(titre).build();
    f.add_css_class("fenetre-bas");
    f.add_css_class("soleos");
    f.init_layer_shell();
    f.set_layer(Layer::Overlay);
    f.set_namespace(Some("soleos-choix"));
    f.set_keyboard_mode(KeyboardMode::Exclusive);
    let carte = gtk::Box::new(gtk::Orientation::Vertical, 0);
    carte.add_css_class("carte-alerte");
    carte.set_size_request(520, -1);
    let bandeau = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    bandeau.add_css_class("alerte-bandeau");
    bandeau.append(&crate::icones::image("r-bouclier-alerte", 46));
    let tb = gtk::Box::new(gtk::Orientation::Vertical, 2);
    tb.set_valign(gtk::Align::Center);
    let st = gtk::Label::new(Some(&surtitre.to_uppercase()));
    st.add_css_class("surtitre-alerte");
    st.set_xalign(0.0);
    let t = gtk::Label::new(Some(titre));
    t.add_css_class("titre-alerte");
    t.set_xalign(0.0);
    t.set_wrap(true);
    tb.append(&st);
    tb.append(&t);
    bandeau.append(&tb);
    carte.append(&bandeau);
    let corps = gtk::Box::new(gtk::Orientation::Vertical, 14);
    corps.add_css_class("corps-alerte");
    // Le programme en question, s'il est nommé entre guillemets
    if let Some(nom) = texte.split_once('«').and_then(|(_, r)| r.split_once('»')).map(|(n, _)| n.trim().to_string()).filter(|n| !n.is_empty()) {
        let prog = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        prog.add_css_class("carte-programme");
        prog.append(&crate::icones::image("appli", 36));
        let n = gtk::Label::new(Some(&format!("« {nom} »")));
        n.add_css_class("titre-rangee");
        n.set_xalign(0.0);
        n.set_valign(gtk::Align::Center);
        prog.append(&n);
        corps.append(&prog);
    }
    let l = gtk::Label::new(Some(texte));
    l.set_xalign(0.0);
    l.set_wrap(true);
    l.set_max_width_chars(52);
    l.add_css_class("texte-alerte");
    corps.append(&l);
    let rangee = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    rangee.set_halign(gtk::Align::End);
    for c in choix {
        let b = gtk::Button::with_label(&c.texte);
        b.add_css_class("pilule");
        b.add_css_class(c.style);
        let action = Rc::new(c.action);
        let f2 = f.clone();
        b.connect_clicked(move |_| {
            f2.destroy();
            action();
        });
        rangee.append(&b);
    }
    corps.append(&rangee);
    carte.append(&corps);
    f.set_child(Some(&carte));
    f.present();
}
