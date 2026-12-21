# MistralOS

MistralOS est un système d’exploitation expérimental pour PC x86_64, écrit en Rust sans dépendances Cargo externes. Le projet privilégie un petit noyau lisible, des structures à capacité fixe et des pilotes PS/2 sans crate tiers.

## Aperçu sans QEMU

![Aperçu du shell MistralOS avec framebuffer](docs/preview.png)

![Aperçu du bureau MistralOS avec barre des tâches](docs/desktop.png)

Le shell du noyau dessine déjà ses caractères avec `framebuffer::draw_char`. Les images ci-dessous sont générées par le framebuffer logiciel du shell hôte, avec la même police et les mêmes couleurs. Pour les régénérer :

```sh
make preview
```

Pour utiliser le shell hôte et mettre à jour le PNG après chaque commande :

```sh
cargo run --bin preview -- --output build/shell.png
```

Le mode `--demo` produit directement une démonstration du shell sans attendre de saisie ; `--desktop` produit le bureau et sa barre des tâches.

## Fonctionnalités actuelles

- démarrage Multiboot2 avec transition assembleur du mode protégé 32 bits vers le mode long 64 bits ;
- noyau `#![no_std]` utilisant `core` ; `std` est réservé aux tests et outils hôtes, dont l’aperçu PNG ;
- framebuffer 24/32 bits, police bitmap 8×8, couleurs RGB et curseur souris logiciel ;
- clavier PS/2 avec majuscules, verrous et touches fléchées ;
- souris PS/2 avec paquets signés et boutons ;
- allocateur par liste libre de 256 Kio, alignement 16 octets, division et coalescence des blocs ;
- système de fichiers RAM avec 16 fichiers de 512 octets maximum ;
- terminal série et graphique avec les commandes `help`, `ls`, `cat`, `write`, `rm`, `echo`, `color`, `clear`, `mem`, `about`, `desktop` et `reboot` ;
- bureau avec barre des tâches, fenêtres, explorateur et application utilisateur en CPL3 ;

Le chargeur GRUB et QEMU sont des outils de construction et de test sur l’hôte, pas des dépendances Rust du noyau.

## Prérequis

- Rust avec la cible `x86_64-unknown-none` ;
- binutils (`as` et `ld`) ;
- GRUB PC, `grub-mkrescue` et `xorriso` ;
- QEMU (`qemu-system-x86_64`) pour les tests de boot.

Exemple sous Debian/Ubuntu :

```sh
rustup target add x86_64-unknown-none
sudo apt install binutils grub-pc-bin xorriso qemu-system-x86
```

## Construction et tests

```sh
make test          # tests unitaires sur l'hôte
make kernel        # noyau ELF64 bare-metal
make iso           # image ISO bootable
make run           # fenêtre QEMU et sortie série
make run-headless  # QEMU sans fenêtre, terminal sur stdio
```

Sur une machine disposant de KVM et des permissions nécessaires :

```sh
make run QEMU_ACCEL=-enable-kvm
```

## Commandes du terminal

```text
help                         afficher l'aide
ls                           lister les fichiers RAM
cat <fichier>                afficher un fichier
write <fichier> <texte>      créer ou modifier un fichier
rm <fichier>                 supprimer un fichier
echo <texte>                 afficher du texte
color <couleur>              changer la couleur du texte
clear                        effacer l'écran
mem                          afficher les statistiques mémoire
about                        informations sur le noyau
reboot                       redémarrer la machine
```

Les couleurs sont `red`, `green`, `blue`, `yellow`, `cyan`, `magenta`, `white` et `gray`.

## Organisation

- `boot/` : en-tête Multiboot2, transition de mode et script de liaison ;
- `src/multiboot.rs` : parseur des informations de boot et de la carte mémoire ;
- `src/memory.rs` : allocateur et tests de réutilisation/coalescence ;
- `src/framebuffer.rs`, `src/font.rs`, `src/cursor.rs` : affichage graphique ;
- `src/keyboard.rs`, `src/mouse.rs`, `src/io.rs` : entrées PS/2 ;
- `src/fs.rs` : système de fichiers RAM ;
- `src/terminal.rs`, `src/serial.rs` : shell et consoles ;
- `src/bin/preview.rs` : shell hôte et génération PNG sans QEMU ;
- `docs/MODE_USER.md` : GDT, TSS, IDT, pagination et ABI des syscalls.

## Limites du prototype

Le système de fichiers est volatil, les entrées sont interrogées par polling plutôt que par interrupts, et il n’y a pas encore de VFS, de disque persistant, de gestion SMP, d'ordonnanceur de processus ou de protection mémoire fine entre applications. Le mode utilisateur actuel est une démonstration CPL3 avec une zone dédiée de 2 Mio ; voir [MODE_USER.md](docs/MODE_USER.md). Ces éléments constituent les prochaines étapes, pas des fonctionnalités déjà disponibles.

## Police

La police 8×8 est issue de [font8x8](https://github.com/dhepper/font8x8), de Daniel Hepper, publiée dans le domaine public.
