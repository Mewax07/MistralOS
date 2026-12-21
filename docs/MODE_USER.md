# Bureau et mode utilisateur

## Tables x86_64

- GDT : code noyau `0x08`, données noyau `0x10`, code utilisateur `0x1B` (RPL3), données utilisateur `0x23` (RPL3), TSS `0x28`.
- TSS : pile d’interruption ring0 dédiée de 64 Kio ; elle ne chevauche pas la pile du noyau.
- IDT : 256 portes. Les exceptions utilisent le gestionnaire par défaut ; la porte `0x80` est accessible depuis CPL3 (`DPL=3`).
- Tables de pages : le noyau et le framebuffer restent superviseur. Seule la zone `0x800000–0x9FFFFF` est marquée utilisateur, avec les bits `U/S` sur PML4, PDPT et PDE.

## Application et syscalls

`user_main` est du Rust `no_std`, lié à `0x800000`. La pile utilisateur commence à `0x900000`. L’application ne mappe pas le framebuffer : le compositeur du noyau dessine le bureau et ses fenêtres.

ABI utilisateur :

- `rax` : numéro du syscall ;
- `rdi`, `rsi`, `rdx` : arguments ;
- `rax` : valeur de retour.

L’ISR traduit ces registres vers l’ABI C du handler Rust. Les appels actuels sont :

- `0` : interroger le clavier, la souris et la barre des tâches ;
- `1` : dessiner la fenêtre de l’application utilisateur ;
- `63` : quitter l’application et revenir au noyau.

Au boot, le bureau et l’application CPL3 sont lancés. `Échap` ou le bouton `Terminal` de la barre des tâches retourne au shell ring0. La commande `desktop` relance l’application utilisateur.

## Limites de cette étape

Il s’agit d’une démonstration de séparation des privilèges, pas d’un ordonnanceur de processus complet. La zone utilisateur utilise une page de 2 Mio, il n’y a pas encore d’isolation fine entre plusieurs applications, de swap, de protection mémoire fine ou de syscalls complets. Les entrées restent en polling.
