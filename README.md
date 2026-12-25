# Bonne annÃ©e 2027

[CrÃ©er mes vÅ“ux](https://lindecker-charles.github.io/new-year-wasm-annimation/#creer) Â· [Voir la carte de Claude pour Marie](https://lindecker-charles.github.io/new-year-wasm-annimation/?de=Claude&prenom=Marie) Â· [TÃ©lÃ©charger le fichier autonome](https://github.com/LINDECKER-Charles/new-year-wasm-annimation/raw/refs/heads/main/docs/index.html)

[![Bonne annÃ©e 2027, Marie, de la part de Claude. Feux dâ€™artifice au-dessus dâ€™un lac de montagne.](.github/apercu.jpg)](https://lindecker-charles.github.io/new-year-wasm-annimation/?de=Claude&prenom=Marie)

Une carte de vÅ“ux animÃ©e qui tient dans un seul fichier HTML. Lâ€™ouverture dure dix secondes. On peut la passer, la mettre en pause ou la revoir. Avec la rÃ©duction des animations activÃ©e, la carte sâ€™ouvre directement sur les vÅ“ux.

## Envoyer une carte

1. Ouvrez [la page de crÃ©ation](https://lindecker-charles.github.io/new-year-wasm-annimation/#creer) et indiquez votre prÃ©nom.
2. Ajoutez un destinataire ou laissez les deux champs vides pour envoyer la mÃªme carte Ã  plusieurs proches.
3. VÃ©rifiez lâ€™aperÃ§u, puis cliquez sur **CrÃ©er mon lien**. Copiez le lien ou utilisez le partage proposÃ© par votre appareil.

Les noms sont visibles dans lâ€™URL. Toute personne qui reÃ§oit le lien peut les lire. Le formulaire compose le lien dans le navigateur. Pour partager un lien accessible Ã  vos proches, utilisez la version en ligne.

### Musique facultative

Le navigateur mémorise uniquement l’identifiant de la dernière vidéo saisie dans le stockage local. Videz le champ pour effacer ce choix. Ouvrir une carte reçue ne change pas cette préférence.

Le destinataire peut ouvrir la carte avec ou sans YouTube. Le lecteur visible se charge uniquement à sa demande. Si le son ne démarre pas, appuyez sur Lecture dans la vidéo. Certaines vidéos interdisent la lecture intégrée. Le lien sous la vidéo permet de l’ouvrir sur YouTube.

La carte fonctionne hors ligne. La vidéo nécessite Internet et une page servie en HTTP ou HTTPS.

## Personnaliser lâ€™URL

| ParamÃ¨tre | Exemple | Usage |
| --- | --- | --- |
| `de` | Claude | PrÃ©nom de la personne qui signe, requis dans le formulaire |
| `deNom` | Dupont | Nom de la personne qui signe |
| `prenom` | Marie | PrÃ©nom du destinataire |
| `nom` | NoÃ«l | Nom du destinataire |

Exemple avec un accent dans le nomÂ : [`?de=Claude&prenom=Marie&nom=No%C3%ABl`](https://lindecker-charles.github.io/new-year-wasm-annimation/?de=Claude&prenom=Marie&nom=No%C3%ABl).

## ExÃ©cuter et compiler

Ouvrez directement [docs/index.html](docs/index.html) dans un navigateur compatible WebAssembly et WebGL pour lire la carte hors ligne. Pour la modifier, installez Rust avec rustup et PowerShell 7, puis exÃ©cutez Ã  la racine du dÃ©pÃ´tÂ :

```powershell
rustup target add wasm32-unknown-unknown
pwsh -File ./build.ps1
```

Pour tester le partage en local avec Python 3, lancez `python -m http.server 8271 --bind 127.0.0.1 --directory docs` et ouvrez [la page de crÃ©ation locale](http://127.0.0.1:8271/#creer).

## Comment Ã§a marche

- [scene.rs](scene.rs) construit le paysage en perspective. [fireworks.rs](fireworks.rs) calcule les trajectoires des particules.
- [card.html](card.html) contient le formulaire, le dÃ©compte et le rendu WebGL. Sur petit Ã©cran ou en cas de ralentissement, le rendu rÃ©duit sa charge.
- [build.ps1](build.ps1) compile Rust puis intÃ¨gre le module WASM dans [docs/index.html](docs/index.html). GitHub Pages publie ce fichier depuis la branche `main`.

## Participer

[Guide de contribution](CONTRIBUTING.md) Â· [Signaler un problÃ¨me](https://github.com/LINDECKER-Charles/new-year-wasm-annimation/issues/new/choose) Â· [SÃ©curitÃ©](SECURITY.md) Â· [Code de conduite](CODE_OF_CONDUCT.md)
