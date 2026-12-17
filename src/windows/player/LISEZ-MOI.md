# Hammerfest : partie à points dans LiveSplit

Pendant ta partie, LiveSplit affiche les points gagnés dans chaque niveau,
l'écart avec ta meilleure partie et ton score.

![Le tableau pendant une partie](images/tableau.png)

Il te faut [LiveSplit](https://livesplit.org) pour Windows, version 1.8.37.

## Installer

Une seule fois.

1. Ferme LiveSplit.
2. Copie `LiveSplit.HammerfestPoints.dll` dans le dossier `Components` de
   LiveSplit, à côté de `LiveSplit.exe`.
3. Range `hammerfest-points.lss` et `hammerfest-points.lsl` où tu veux, avec tes
   autres splits par exemple. Ton record sera enregistré dans le `.lss` : garde-le.
4. Ouvre LiveSplit et fais un clic droit dessus :
   - **Open Splits › From File...** : choisis `hammerfest-points.lss` ;
   - **Open Layout › From File...** : choisis `hammerfest-points.lsl`.

   ![Le menu du clic droit](images/menu.png)

5. Clic droit › **Edit Splits...** : clique sur **Activate**, puis sur **OK**.
   Si le bouton affiche **Deactivate**, l'autosplitter tourne déjà.

   ![Le bouton Activate dans Edit Splits](images/activate.png)

Le `.lss` règle déjà l'autosplitter en mode points : tu n'as rien à cocher.

## Jouer

Lance une partie, dans un seul jeu à la fois. LiveSplit remplit le tableau tout
seul.

- **Points** : ce que tu as gagné dans le niveau.
- **Écart** : tes points du niveau moins ceux de ton record au même niveau. Vert
  si tu es devant, rouge si tu es derrière. En entrant dans un niveau, l'écart
  part en négatif, puis remonte à chaque point que tu marques.
- **-** : rien à comparer. Pendant ta première partie, tu n'en verras pas d'autre.

Une partie perdue compte : ton record est ton meilleur score, que tu prennes
l'ascenseur ou non. Si tu quittes une partie en route, elle ne peut pas devenir
ton record.

## Sauvegarder ton record

Avant de fermer LiveSplit, fais clic droit › **Save Splits**. Sinon, tu perds
ton record.

LiveSplit peut te demander *Would you like to save this run as a Personal
Best?*. Il parle du temps : réponds **Non**, tes points seront enregistrés
quand même.

![Réponds Non](images/personal-best.png)

## Si ça ne marche pas

| Ce que tu vois | Ce que tu fais |
| --- | --- |
| Aucun tableau | Vérifie que le `.dll` est dans `Components`, puis redémarre LiveSplit. |
| Le tableau reste vide en jeu | Clic droit › **Edit Splits...** : clique sur **Activate** s'il est affiché. Puis **Settings** : coche **Mode points**. Le réglage compte à partir de la partie suivante. |
| Un record qui ne te ressemble pas | Garde un `.lss` par mode de jeu, et un par jeu de la communauté. |

Autre chose ? Signale-le sur
[GitHub](https://github.com/cmnemoi/hammerfest-autosplitter/issues).
