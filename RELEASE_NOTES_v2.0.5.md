# Malvision v2.0.5

Améliorations UX et ergonomiques ciblées sur la gestion des identifiants, le Wake-on-LAN, l'arborescence et la barre de filtres multi-coffres.

## Identifiants & Secrets

- **Cartes de secrets lisibles sans troncature prématurée** : mise en page stricte en **2 colonnes** donnant toute la largeur disponible au nom du secret (retour à la ligne propre sur 2 lignes max avec infobulle `title`) et regroupant l'utilisateur monospace ainsi que la pilule du coffre sur une ligne méta dédiée.
- **Barre de récap et filtres par coffre** : ajout de la même barre de pilules filtrantes avec compteurs que dans *Snippets & Commandes rapides* (`Tous (N)`, puis un filtre cliquable par coffre déverrouillé avec son icône et son nombre de clés).

## Wake-on-LAN unifié

- **Action unique `Wake-on-LAN`** : suppression de la double entrée *Wake-on-LAN* / *Réveiller & attendre* dans le menu contextuel et l'inspecteur de connexion. L'action unique envoie immédiatement le paquet magique, affiche un toast informatif et surveille le réveil de la machine en arrière-plan de façon non bloquante (notification à la mise en ligne ou fin de délai discrète).
- **Nettoyage backend** : suppression de la commande dupliquée `send_wake_on_lan` devenue inutilisée.

## Arborescence, Favoris & Prioritaires

- **Suppression du concept d'« Épinglé » dans l'interface** : ne restent que deux concepts clairs : **Favoris (`⭐`)** (section dédiée **`FAVORIS`** en haut de la barre latérale et filtre étoile) et **Prioritaire (`⚡`)** (remontée en tête de conteneur sans polluer les favoris). La compatibilité lecture/écriture avec les anciens coffres `.mvault` contenant `is_pinned` est intégralement préservée.
- **Connexions racine prioritaires remontées tout en haut** : les connexions hors dossier marquées prioritaires (`⚡`) s'affichent désormais **au-dessus** des dossiers racine (ordre : `racine prioritaires` → `dossiers racine` → `racine normales`), tout comme les connexions prioritaires à l'intérieur de chaque dossier.
- **Barre de filtres coffres sur 1 seule ligne fixe** (`SidebarScopeBar`) : remplacement du contrôle à largeur égale par des pilules compactes (`Tous`, bouton étoile `⭐` Favoris, puis noms complets des coffres déverrouillés) de hauteur constante (`h-7`), sans retour à la ligne ni décalage vertical. En cas de débordement (3+ coffres ou noms longs), défilement horizontal fluide à la molette avec fondu optique latéral.
