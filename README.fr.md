<p align="center"><img src="docs/captures/banniere-fr.png" alt="SoleOS : le système qui rend votre ordinateur simple, rapide et sûr" width="900"></p>

<p align="center">
<a href="https://github.com/SoleOS-project/SoleOS/releases/latest"><img src="https://img.shields.io/badge/T%C3%A9l%C3%A9charger-SoleOS%20v1.3-FFC23D?style=for-the-badge&labelColor=0B1020" alt="Télécharger SoleOS v1.3"></a>
</p>

<p align="right"><a href="README.md">English version</a></p>

# SoleOS

**Le système qui rend votre ordinateur simple, rapide et sûr.**
Sans compte, sans publicité, sans pistage : un ordinateur qui marche, même un vieux PC.
SoleOS est basé sur Debian 13, avec une interface écrite en Rust/GTK 4.

<table>
<tr>
<td width="33%" valign="top"><h3>🔋 Économe</h3>3,5 W au repos, mesurés sur un portable Chuwi CoreBook Air Plus. Sur batterie, SoleOS baisse l'écran, met le processeur et le Wi-Fi en économie, tout seul.</td>
<td width="33%" valign="top"><h3>🛡️ Sûr</h3>Vos fichiers sont chiffrés. Un gardien vous prévient si un programme veut se lancer en cachette. La sauvegarde garde 3 mois d'historique : un rançongiciel ne remplace jamais vos bons fichiers.</td>
<td width="33%" valign="top"><h3>✨ Simple</h3>Pas de compte, pas de publicité. Trois questions au premier démarrage, puis des mises à jour invisibles, avec retour en arrière automatique en cas de problème.</td>
</tr>
</table>

> **Démarrage rapide**
> 1. Téléchargez l'ISO dans [Releases](https://github.com/SoleOS-project/SoleOS/releases/latest).
> 2. Copiez-la sur une clé USB (par exemple avec Balena Etcher).
> 3. Démarrez l'ordinateur sur la clé : essayez SoleOS, puis installez-le (ou mettez-le à jour).

## Nouveau dans la v1.3

<table>
<tr>
<td width="33%" valign="top"><img src="docs/captures/sauvegarde.png" alt="Sauvegarde"><br><b>Sauvegarde avec historique</b><br>Un clic, ou chaque semaine tout seul. Retrouvez un fichier tel qu'il était le jour de votre choix.</td>
<td width="33%" valign="top"><img src="docs/captures/gardien.png" alt="Gardien de sécurité"><br><b>Gardien de sécurité</b><br>Un programme veut démarrer avec SoleOS ? Vous êtes prévenu, et vous le retirez d'un clic.</td>
<td width="33%" valign="top"><img src="docs/captures/batterie.png" alt="Batterie"><br><b>Batterie économe</b><br>Économies automatiques sur batterie, consommation en direct et autonomie réaliste.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/captures/reglages.png" alt="Réglages"><br><b>Plus beau</b><br>Réglages en grandes cartes de couleur, choix en images, fenêtres sombres et élégantes.</td>
<td width="33%" valign="top"><img src="docs/captures/applications.png" alt="Applications"><br><b>Des milliers d'applications en un clic</b><br>Bureautique, photos, musique, jeux : la sélection SoleOS, vérifiée, et toute la logithèque Flathub.</td>
<td width="33%" valign="top"><img src="docs/captures/imprimantes.png" alt="Imprimantes"><br><b>Imprimantes</b><br>Trouvées toutes seules sur le réseau, cartouches dessinées avec leur niveau, page de test en un clic.</td>
</tr>
</table>

## En images

<p align="center"><img src="docs/captures/bureau.png" width="890" alt="Le bureau de SoleOS v1.3"></p>
<p align="center">
<img src="docs/captures/apropos.png" width="440" alt="À propos de SoleOS"> <img src="docs/captures/taille.png" width="440" alt="Taille d'affichage en vignettes">
</p>

## Pour qui ?

- **Les familles et les seniors** : un ordinateur qui ne pose pas de questions et ne se dérègle pas.
- **Les écoles et les associations** : gratuit, sans compte, facile à remettre à neuf.
- **Les PC reconditionnés** : SoleOS redonne vie à un vieil ordinateur.
- **Les petites entreprises** : postes simples et sûrs, sauvegarde comprise (usage interne gratuit).

## Tout ce que fait SoleOS

- **Facile** : une barre d'applications à gauche, un menu « S » en bas à gauche, des réglages en grandes cartes. Trois questions au premier démarrage, et c'est prêt.
- **Vos fichiers sont chiffrés** : un code à 6 chiffres (puce TPM) ou un mot de passe, et une clé de secours sur papier.
- **Mises à jour invisibles** : préparées sur une deuxième copie du système, appliquées au redémarrage, avec retour automatique en arrière en cas de problème.
- **Nouvelle version sans tout réinstaller** : démarrez sur la clé de la nouvelle version et choisissez « Mettre à jour SoleOS » ; fichiers, applications, mails, navigateur, réglages et code sont gardés.
- **Sauvegarde en un clic** vers une clé USB, un disque ou un NAS, chaque semaine si vous le voulez. Rien n'est jamais effacé dans la sauvegarde, et les anciennes versions de vos fichiers sont gardées 3 mois.
- **Gardien de sécurité** : vous êtes prévenu si un programme s'installe pour se lancer à l'ouverture de session, et vous pouvez le retirer d'un clic.
- **Économie d'énergie automatique** sur batterie : écran, processeur et Wi-Fi.
- **Mode grand confort** : textes plus grands et pointeur bien visible.
- **Réparation intégrée** : remise à neuf du système en gardant vos fichiers (Réglages → Réparer ou réinitialiser).
- **Notifications** : nouveaux mails signalés par une enveloppe dans la barre du bas.
- **Vie privée** : aucun compte, aucune télémétrie, rien n'est envoyé sans votre accord ; navigateur sans publicités ni traqueurs, cookies tiers bloqués.
- **Applications** : LibreOffice, Thunderbird, Chromium, VLC, KeePassXC, et la logithèque Flathub ; paquets `.deb` et AppImage acceptés dans un espace séparé.
- **6 langues** : français, anglais, italien, espagnol, allemand, chinois simplifié.

## Documentation

- [Guide d'utilisation (PDF)](docs/SoleOS-v1-guide-utilisation.pdf)
- [Fiche technique (PDF)](docs/SoleOS-v1-fiche-technique.pdf)

## Signaler un problème

Dans SoleOS : menu **S** → **Signaler un problème** (un message est préparé avec un relevé technique, sans aucun mot de passe).
Ou ouvrez une *issue* sur ce dépôt en décrivant l'ordinateur (marque, modèle) et le problème.

<details>
<summary><b>Configuration conseillée</b></summary>

Processeur x86-64 (Intel, AMD), 4 Go de mémoire (8 Go conseillés), 32 Go de disque (SSD conseillé), UEFI (Secure Boot accepté) ou BIOS, puce TPM 2.0 conseillée. PC très récent : noyau récent proposé au démarrage de la clé (Échap) et dans Réglages → À propos.

</details>

<details>
<summary><b>Fabriquer l'image ISO</b></summary>

Sur une machine Debian 13 (amd64), en root, avec tout le contenu de ce dépôt dans un même dossier :

```sh
bash construire-iso-soleos.sh
```

Résultat : `SoleOS-<version>.iso` et son empreinte `SoleOS-<version>.iso.sha256`. Copiez l'ISO sur une clé USB (par exemple avec `dd` ou Balena Etcher), démarrez dessus : la clé s'ouvre en mode essai, puis propose **Installer SoleOS sur cet ordinateur** (ou **Mettre à jour SoleOS** s'il est déjà installé).

Recompiler l'interface (facultatif, les programmes compilés sont fournis) :

```sh
cd source/soleos-accueil && cargo build --release
```

> Depuis la v1.1, tous les noms techniques sont `soleos-*` (commandes, services, partitions `SOLEOS-*`, `ID=soleos`). Les anciens noms `flashos-*` (nom de travail du projet) restent reconnus sur les ordinateurs installés avant la v1.1.

</details>

<details>
<summary><b>Contenu du dépôt</b></summary>

| Dossier / fichier | Rôle |
|---|---|
| `construire-iso-soleos.sh` | construction de l'ISO |
| `soleos-accueil`, `soleos-applications`, `soleos-installateur`, `soleos-bluetooth` | interface compilée (Rust) |
| `soleos-installer`, `soleos-systeme`, `soleos-securite` | outils système (bash) : installation, mises à jour A/B, chiffrement |
| `source/` | code source de l'interface et des outils |
| `locale/`, `po/` | traductions (6 langues) |
| `fonds/`, `polices/`, `craft/` | fonds d'écran, polices, icônes |
| `outils/` | logo, fichiers système, utilitaires |
| `docs/` | guide, fiche technique, captures, rapports de tests |
| `source/materiel/chuwi-son/` | haut-parleurs du Chuwi CoreBook Air Plus : [Chuwi-CoreBook-Air-Audio-Fix](https://github.com/avrora13377/Chuwi-CoreBook-Air-Audio-Fix) (licence MIT, merci à ses auteurs) |

</details>

## Licence

**SoleOS est gratuit, mais pas pour faire de l'argent avec.**

- ✅ **Gratuit** pour les particuliers, les associations sans but lucratif (y compris lorsqu'elles revendent des ordinateurs reconditionnés), les écoles, les administrations, et l'usage interne des entreprises.
- 💼 **Usage commercial** (vente d'ordinateurs équipés de SoleOS, service payant, intégration dans un produit…) : une licence est nécessaire. Contact : **gdarco7@gmail.com**

Licence : [PolyForm Noncommercial 1.0.0](https://polyformproject.org/licenses/noncommercial/1.0.0/) avec autorisations supplémentaires, voir [LICENSE](LICENSE).
SoleOS est fourni « tel quel », sans garantie. Les logiciels tiers inclus (Debian, LibreOffice, Chromium…) gardent leurs propres licences.

© 2026 GDH — créé par Giuseppe D'Arco.
