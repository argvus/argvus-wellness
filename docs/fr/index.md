---
title: ARGVUS Wellness
description: Rappels privés et locaux pour reposer les yeux, boire de l’eau et bouger, dans une fenêtre ou dans le terminal.
---

# ARGVUS Wellness

ARGVUS Wellness vous rappelle de reposer vos yeux, de boire de l’eau et de bouger. Il fonctionne uniquement sur votre ordinateur. Il n’a pas d’accès au réseau et n’envoie aucune télémétrie. Les durées par défaut sont des points de départ, pas un avis médical.

ARGVUS Wellness fonctionne sans le bureau ARGVUS. Avec le bureau ARGVUS, ses couleurs viennent du thème actif, et `argvus wellness` exécute les mêmes commandes.

```bash
argvus-wellness            # fenêtre, ou l’interface du terminal si aucun écran n’est disponible
argvus-wellness --gui      # fenêtre
argvus-wellness --tui      # interface du terminal
argvus-wellness status     # minuteurs et eau du jour
```

## Rappels

Il existe trois rappels :

- **Soin des yeux** : toutes les 20 minutes, une pause de 20 secondes. Regardez au loin.
- **Hydratation** : toutes les 45 minutes. Buvez un verre (250 ml). Il n’y a pas de pause.
- **Mouvement** : toutes les 60 minutes, une pause de 2 minutes. Levez-vous et bougez.

Chaque rappel a son propre compte à rebours. Un seul rappel est affiché à la fois, et il y a une minute d’écart entre deux rappels. Un rappel ne recommence à compter qu’après avoir reçu une réponse ou expiré.

Répondez à un rappel avec **Fait**, **Reporter** ou **Ignorer**. Soin des yeux et Mouvement ont aussi **Commencer la pause**. Pour l’eau, **Fait** enregistre un verre. Un rappel auquel personne ne répond dans les deux minutes compte comme sans réponse.

## Affichage des rappels

Le réglage **Affichage des rappels** choisit le style :

- **Notification** : les rappels sont des notifications du bureau, avec les mêmes réponses sous forme de boutons. Les pauses s’ouvrent quand même sous forme de carte, car une pause a besoin d’un compte à rebours.
- **Carte à l’écran** (par défaut) : une carte flottante avec les réponses.
- **Pause en plein écran** : Soin des yeux et Mouvement ouvrent tout de suite une pause en plein écran. Hydratation utilise la carte.

Si une carte ne peut pas s’ouvrir, une notification du bureau est utilisée à la place. Appuyez sur **Échap** ou fermez la carte pour l’ignorer.

## Pauses et absence

Si l’ordinateur est en veille pendant 5 minutes ou plus, Soin des yeux et Mouvement recommencent leur compte à rebours, car vous étiez absent de l’écran. Il en va de même si le service a été arrêté pendant 5 minutes ou plus après l’échéance d’un rappel. Hydratation n’est pas réinitialisée.

## Fenêtre

La fenêtre s’ouvre avec `argvus-wellness` lorsqu’un écran est disponible, ou avec `argvus-wellness --gui`. La relancer ramène la fenêtre ouverte au premier plan.

La fenêtre comporte cinq pages : **Aperçu**, **Soin des yeux**, **Hydratation**, **Mouvement** et **Paramètres**. L’aperçu affiche les prochains rappels, l’eau du jour et les actions rapides. La page Hydratation ajoute un verre ou une autre quantité, et modifie ou supprime les entrées du jour.

| Touche | Action |
|---|---|
| Ctrl+1 à Ctrl+5 | Changer de page |
| Tab | Passer d’une commande à l’autre |
| Entrée | Sélectionner |
| Ctrl+P | Suspendre ou reprendre les rappels |
| F5 | Actualiser |
| Échap | Fermer un dialogue, ou fermer la fenêtre |

## Interface du terminal

`argvus-wellness --tui` ouvre l’interface du terminal. Elle a les mêmes pages et les mêmes actions que la fenêtre.

| Touche | Action |
|---|---|
| Tab, Maj+Tab, 1 à 5 | Changer de page |
| Haut, Bas, j, k | Se déplacer |
| Gauche, Droite, h, l | Modifier un réglage |
| Entrée, Espace | Sélectionner |
| P | Suspendre ou reprendre les rappels |
| Suppr, D | Supprimer l’entrée d’eau sélectionnée |
| F5 | Actualiser |
| ? ou F1 | Afficher les touches |
| Q, Échap | Quitter depuis une page ; Échap revient en arrière sur les autres écrans |
| Ctrl+C | Quitter |

Lancée hors d’un terminal, par exemple depuis le menu des applications, elle s’ouvre dans une fenêtre de terminal grâce à `argvus tui-terminal`. Cela nécessite le paquet `argvus`.

## Choisir l’interface

`argvus-wellness` sans option choisit l’interface dans cet ordre :

1. L’option `--gui` ou `--tui`.
2. Sans écran (`WAYLAND_DISPLAY` ou `DISPLAY`), l’interface du terminal.
3. Avec ARGVUS installé, le choix du Centre de contrôle ARGVUS : Apparence → Style des applications → Interfaces des applications.
4. Sinon, la fenêtre.

## Pause et ne pas déranger

**Suspendre** arrête tous les rappels et fige les comptes à rebours. Utilisez **Suspendre 1 heure** dans les actions rapides, ou exécutez `argvus-wellness pause --duration 30m`. Sans durée, la pause dure jusqu’à la reprise. Exécutez `argvus-wellness resume` pour la terminer.

Lorsque **Attendre pendant « Ne pas déranger »** est activé (par défaut), les rappels attendent tant que le mode « Ne pas déranger » est actif. ARGVUS Wellness ne détecte ce mode que dans Dunst. Avec un autre serveur de notifications, il considère que le mode « Ne pas déranger » est désactivé.

## Icône de la barre des tâches

L’icône de la barre des tâches est désactivée par défaut. Activez-la dans Control Center → Apparence → Barre des tâches → Icônes → Modules optionnels → ARGVUS Wellness (`/taskbar/icons/wellness_enabled`). L’option n’apparaît que si le paquet optionnel `argvus-wellness` est installé.

L’icône prend ses couleurs du thème : normale pendant le fonctionnement des rappels, couleur d’accent lorsqu’un rappel est affiché, couleur de pause en pause et couleur atténuée lorsque le service est arrêté. Son info-bulle affiche le prochain rappel et son heure, le rappel affiché (ou l’état de pause ou d’arrêt) et l’eau du jour. Le clic gauche ouvre ARGVUS Wellness dans l’interface choisie. Le clic droit met en pause ou reprend les rappels, et démarre le service s’il est arrêté. Lire l’état pour l’icône ne démarre jamais le service.

## Lancer avec la session

Le démarrage automatique est désactivé par défaut. La première fois qu’une interface s’ouvre, elle demande : **Lancer les rappels avec votre session ?** Choisissez **Pas maintenant** pour le garder désactivé.

Le réglage **Lancer avec la session** active le service utilisateur systemd `argvus-wellness.service`. Sans lui, le service démarre quand même lorsqu’une interface ou la ligne de commande en a besoin.

## Paramètres

Les réglages sont enregistrés dans `config.toml`. Modifiez-les dans la page Paramètres de la fenêtre ou de l’interface du terminal. Une clé absente du fichier prend sa valeur par défaut. Si le fichier n’est pas valide, ou si une valeur est hors de sa plage, les valeurs par défaut sont utilisées et le fichier est conservé.

**Effacer l’historique** (Paramètres, Données) supprime chaque entrée d’eau et chaque rappel auquel on a répondu. Vos réglages restent.

| Réglage | Clé | Par défaut | Valeurs admises |
|---|---|---|---|
| Affichage des rappels | `delivery` | `overlay` | `gentle`, `overlay`, `immersive` |
| Durée du report | `snooze_minutes` | 5 | 1 à 120 minutes |
| Attendre pendant « Ne pas déranger » | `respect_do_not_disturb` | `true` | `true`, `false` |
| Soin des yeux | `eye.enabled`, `eye.interval_minutes`, `eye.break_seconds` | `true`, 20, 20 | intervalle de 1 à 480 minutes ; pause de 5 à 3600 secondes |
| Hydratation | `hydration.enabled`, `hydration.interval_minutes`, `hydration.glass_ml`, `hydration.goal_ml` | `true`, 45, 250, 0 | intervalle de 1 à 480 minutes ; verre de 10 à 5000 ml ; objectif 0 (aucun objectif) à 20000 ml |
| Mouvement | `movement.enabled`, `movement.interval_minutes`, `movement.break_seconds` | `true`, 60, 120 | intervalle de 1 à 480 minutes ; pause de 5 à 3600 secondes |

## Où sont vos données

| Données | Emplacement |
|---|---|
| Paramètres | `~/.config/argvus/wellness/config.toml` |
| Historique : réponses et eau | `~/.local/share/argvus/wellness/wellness.db` |
| Minuteurs : échéance de chaque rappel | `~/.local/state/argvus/wellness/timers.json` |

Les dossiers appartiennent à votre utilisateur. Les données ne quittent jamais votre ordinateur. Les variables `XDG_CONFIG_HOME`, `XDG_DATA_HOME` et `XDG_STATE_HOME` modifient ces dossiers lorsqu’elles contiennent des chemins absolus.

## Référence de la ligne de commande

Les durées s’écrivent par exemple `90s`, `25m` ou `1h30m`. La plus longue est de 24 heures. `--day` attend une date au format `AAAA-MM-JJ`. Exécutez `argvus-wellness --help` pour la liste complète.

| Commande | Rôle |
|---|---|
| `argvus-wellness status [--json \| --taskbar] [--follow]` | Minuteurs et eau du jour. Ne démarre pas le service. Avec `--taskbar`, une ligne JSON avec `text`, `tooltip` et `class` (`running`, `reminder`, `paused` ou `stopped`) pour l’icône de la barre des tâches ; ne se combine pas avec `--json`. |
| `argvus-wellness done` | Marque le rappel affiché comme fait. Pour l’eau, enregistre un verre. |
| `argvus-wellness snooze [--duration DURÉE]` | Réaffiche plus tard le rappel affiché. Sans durée, le délai configuré. |
| `argvus-wellness skip` | Ignore le rappel affiché. |
| `argvus-wellness pause [--duration DURÉE \| --toggle]` | Arrête les rappels jusqu’à `resume`, ou pendant une durée. Avec `--toggle`, met en pause les rappels en cours ou les reprend s’ils sont en pause ; un service arrêté est seulement démarré, avec les rappels actifs. Ne se combine pas avec `--duration`. |
| `argvus-wellness resume` | Reprend après une pause. |
| `argvus-wellness break start eye\|movement` | Commence une pause maintenant. |
| `argvus-wellness hydration add [ML]` | Enregistre de l’eau. Sans quantité, un verre. |
| `argvus-wellness hydration list [--json]` | Liste les entrées d’eau du jour. |
| `argvus-wellness hydration edit ID ML` | Modifie la quantité d’une entrée. |
| `argvus-wellness hydration remove ID` | Supprime une entrée. |
| `argvus-wellness stats [--today \| --day AAAA-MM-JJ] [--json]` | Affiche ce qui a été fait un jour donné. |
| `argvus-wellness completions SHELL` | Affiche le script de complétion d’un shell. |

## Codes de sortie

| Code | Signification |
|---|---|
| 0 | Succès |
| 1 | Échec |
| 2 | Mauvaise utilisation |
| 3 | Le service n’est pas disponible |
| 4 | Rien à faire : aucun rappel n’est affiché, ou le rappel a déjà reçu une réponse ou n’existe plus |

## Pas encore inclus

Les minuteurs Pomodoro, la détection d’inactivité et du plein écran, les sons, les profils, le temps d’écran, les exercices de respiration et un rappel de clignement ne sont pas inclus dans cette version.
