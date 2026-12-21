# MistralOS

MistralOS est un projet de système d’exploitation expérimental pour PC x86_64, écrit en Rust sans dépendances Cargo externes.

## Contrainte technique

Le noyau bare-metal utilisera `#![no_std]` avec `core` et, lorsque nécessaire, `alloc`. La bibliothèque standard Rust (`std`) est réservée aux outils exécutés sur l’hôte, car `std` dépend déjà des services d’un système d’exploitation. Aucun crate tiers ne sera requis par le noyau.

## Fonctionnalités visées

- chargeur de démarrage et noyau x86_64 ;
- gestionnaire de mémoire avec allocation suivie ;
- terminal textuel coloré et commandes interactives ;
- framebuffer et curseur de souris ;
- claviers PS/2 et souris PS/2 ;
- système de fichiers simple avec fichiers de démonstration ;
- exécution sous QEMU, avec KVM lorsque le matériel et les permissions le permettent.

## État du projet

Le dépôt vient d’être initialisé. L’implémentation du chargeur, du noyau et des pilotes sera ajoutée par étapes, avec des vérifications de compilation et de boot lorsque les outils sont disponibles.
