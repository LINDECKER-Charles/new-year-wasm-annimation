# Contribuer à Bonne année 2027

Les retours sur téléphone sont particulièrement utiles. Pour signaler un problème, précisez le modèle, le navigateur, les étapes et le résultat attendu. Utilisez des noms fictifs dans les captures et les liens publics.

## Préparer une modification

1. Créez une branche depuis `main` dans votre fork.
2. Suivez les [instructions de compilation](README.md#exécuter-et-compiler).
3. Modifiez les sources Rust ou le modèle `card.html`. Reconstruisez avec `pwsh -File ./build.ps1` et incluez le fichier généré `docs/index.html` dans la même proposition.
4. Décrivez le changement et les vérifications faites. Pour une évolution visuelle, joignez une capture avant et après.

## Vérifier la carte

- Ouvrez le fichier HTML hors ligne. Vérifiez le décompte, la pause, la reprise et la relecture.
- Testez la création avec un prénom accentué puis sans destinataire. Ouvrez chaque lien dans un nouvel onglet et vérifiez la signature.
- Contrôlez les petits écrans et le mode de réduction des animations. Précisez si le téléphone a été simulé.
- Vérifiez que la carte reste autonome et que le rendu ne charge aucune ressource externe.

[GitHub Actions](https://github.com/LINDECKER-Charles/new-year-wasm-annimation/actions/workflows/check.yml) reconstruit la carte et vérifie que le HTML correspond au modèle et que les deux modules WebAssembly exposent les fonctions attendues. Pour les changements Rust, vérifiez également le comportement de la version fournie dans la pull request.
