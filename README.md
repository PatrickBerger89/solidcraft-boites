# Boîtes / Boxes pour SolidCraft

*English below.*

## Français

Un bouton **Boîte / Box** dans le ruban. Il fait une boîte et son couvercle, deux pièces
séparées, posées côte à côte comme elles s'impriment.

- **Formes** : carrée, rectangulaire (coins arrondis au rayon choisi, 0 pour des coins vifs),
  ronde, ovale (une ellipse).
- **Dimensions** : extérieures, en mm. La paroi garde la même épaisseur tout autour, y compris
  sur l'ovale.
- **Couvercle emboîté** : une lèvre entre dans la boîte, avec le jeu choisi tout autour
  (0,2 mm par défaut). Fermé, le dessus du couvercle prolonge la paroi de la boîte.
- **Clipser (option)** : un bourrelet sur la lèvre se clipse dans une rainure de la paroi. Le
  **serrage** dit de combien le bourrelet dépasse la paroi (0,2 mm par défaut). Sur une boîte
  carrée ou rectangulaire, le bourrelet s'arrête à 3 mm de chaque coin arrondi, où la lèvre ne
  plie presque pas ; sur une ronde ou une ovale, il fait le tour. Le flanc qui entre en premier
  est à 30° (le couvercle glisse en place), celui qui retient à 45° : rien à supporter à
  l'impression. La paroi doit rester épaisse d'au
  moins 0,8 mm derrière la rainure, sinon le plugin le dit.
- **Charnière (option, boîtes carrées et rectangulaires)** : le couvercle pivote sur l'arrière
  (un grand côté). 5 charnons (3 sur une boîte courte), ceux des bouts à la boîte ; leur haut
  affleure le dessus du couvercle. L'axe est un bout de **filament de 1,75 mm** (trou de 2,1 mm),
  à couper à la longueur indiquée et à glisser dans les charnons. Une ailette derrière chaque
  charnon de la boîte arrête le couvercle vers 96°. Le devant de la lèvre est arrondi autour de
  l'axe pour passer devant la paroi en s'ouvrant. Avec le clip, le bourrelet ne reste que devant :
  il tient le couvercle fermé et se dégage dans les premiers degrés. Le dessus du couvercle fait
  3 mm au plus. Les charnons s'impriment sans support (dessous à 45°).

**Congé du haut** : 0,5 mm par défaut, il arrondit l'arête du dessus du couvercle ; sans
couvercle, le haut de la paroi, dedans et dehors (la moitié de la paroi au plus). 0 pour des arêtes
vives. Au-delà de 1,5 mm, le bas de l'arrondi du couvercle pend dans le vide à l'impression.

**Compartiments** :
- *Cloisons fixes* : une grille de cases (en longueur × en largeur) pour une boîte carrée ou
  rectangulaire, des parts depuis le centre (2 à 12) pour une ronde ou une ovale. Les cloisons
  s'arrêtent sous la lèvre du couvercle (à 1 mm du bord sans couvercle), ou à la hauteur demandée.
- *Séparateurs amovibles* (boîtes carrées et rectangulaires) : en travers (glissières sur les grandes
  parois), en long (sur les petites) ou dans les deux sens. On choisit le nombre de séparateurs de chaque
  sens ; les glissières sont réparties pour des cases égales, une plaque par glissière. Dans les deux
  sens, les plaques s'emboîtent par des encoches à mi-hauteur (en haut pour celles en travers, en bas
  pour celles en long). Les plaques s'impriment à plat devant la boîte, avec 0,25 mm de jeu de chaque
  côté dans la glissière et dans les encoches.
- *Fond arrondi* : le fond remonte en arrondi contre les parois de chaque case. Quand il est plus
  large que les coins intérieurs de la boîte, les cases prennent des coins plus larges : la paroi
  s'épaissit un peu dans les coins, sous la lèvre.

**Impression** : la boîte sur son fond, ouverte vers le haut ; le couvercle sur son dessus,
lèvre vers le haut.

**Langue** : le choix **Langue / Language**, en haut de la fenêtre, met les réglages, les
messages et les noms des pièces en français ou en anglais. La fenêtre s'ouvre dans la dernière
langue employée. Une valeur tapée dans une langue passe dans l'autre, sauf si on l'a aussi
modifiée dans l'autre langue. Un script donne `lang` (`fr` ou `en`) et les clés de cette langue
(`height`, ou `height_en` en anglais).

## English

A **Boîte / Box** button on the ribbon. It makes a box and its lid, two separate parts set
side by side as they print.

- **Shapes**: square, rectangular (corners rounded to the chosen radius, 0 for sharp
  corners), round, oval (an ellipse).
- **Sizes**: outside, in mm. The wall keeps the same thickness all round, the oval's too.
- **Push-on lid**: a lip goes into the box with the chosen clearance all round (0.2 mm by
  default). Closed, the lid's top lines up with the box's wall.
- **Snap fit (option)**: a bead on the lip snaps into a groove in the wall. The **grip** is how
  far the bead overlaps the wall (0.2 mm by default). On a square or rectangular box the bead
  stops 3 mm from each rounded corner, where the lip hardly bends; on a round or oval one it goes
  all round. The flank that goes in first is at 30° (the lid slides into place), the one that
  holds at 45°: nothing to support when printing. At least 0.8 mm of wall must stay behind the groove, or the
  plugin says so.
- **Hinge (option, square and rectangular boxes)**: the lid pivots on the back (a long side).
  5 knuckles (3 on a short box), the end ones on the box; their top lines up with the lid's top.
  The pin is a piece of **1.75 mm filament** (2.1 mm hole), cut to the length given and slid
  through the knuckles. A fin behind each box knuckle stops the lid at about 96°. The front of the
  lip is rounded about the axis so it clears the wall as it opens. With the snap fit, the bead
  stays only at the front: it holds the lid shut and lets go in the first few degrees. The lid's
  top is 3 mm at most. The knuckles print without supports (45° underside).

**Top fillet**: 0.5 mm by default, it rounds the edge of the lid's top; without a lid, the top of
the wall, inside and out (half the wall at most). 0 for sharp edges. Above 1.5 mm the bottom of the
lid's round hangs in the air when printing.

**Compartments**:
- *Fixed dividers*: a grid of compartments (along the length × along the width) for a square or
  rectangular box, slices from the centre (2 to 12) for a round or oval one. The dividers stop under
  the lid's lip (1 mm below the rim without a lid), or at the height you give.
- *Removable dividers* (square and rectangular boxes): across (slots on the long walls), lengthwise
  (on the short walls) or both ways. You choose how many dividers each way; the slots are spread for
  equal compartments, one plate per slot. Both ways, the plates interlock through notches halfway up
  (at the top for those across, at the bottom for the lengthwise ones). The plates print flat in front
  of the box, with 0.25 mm of play on each side in the slot and in the notches.
- *Rounded floor*: the floor curves up into the walls of each compartment. When it is wider than
  the box's inner corners, the compartments get wider corners: the wall thickens a little in the
  corners, under the lip.

**Printing**: the box on its floor, open side up; the lid on its top, lip up.

**Language**: the **Langue / Language** choice at the top of the window puts the settings, the
messages and the parts' names in French or English. The window opens in the language last
used. A value typed in one language carries over to the other, unless it was changed there
too. A script gives `lang` (`fr` or `en`) and that language's keys (`height`, or `height_en`
in English).

## Construire / Building

`./build.sh` (Rust avec la cible `wasm32-unknown-unknown`, `wasm-tools`, Python 3).

Le code commun vient d'[omicore](https://github.com/omigamedev/omicore) (licence MIT,
`LICENSE-omicore`). / The shared code comes from omicore (MIT licence, `LICENSE-omicore`).
