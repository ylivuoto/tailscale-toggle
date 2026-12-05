# toggle-ts

toggle-ts käynnistää Tailscale-yhteyden käyttäjätilassa 64-bittisessä Debianissa (x86-64). Rustilla tehty GTK 4- ja libadwaita-käyttöliittymä seuraa GNOMEn vaaleaa tai tummaa ulkoasua. Yhteyden voi muodostaa ja katkaista **Tailscale-yhteys**-kytkimellä. Ikkunasta voi myös avata kirjautumissivun selaimessa ja tarkistaa Tailscalen IPv4-osoitteen. Ikkunan sulkeminen katkaisee yhteyden.

## AppImagen rakentaminen

Rakenna paketti Debian 13:ssa (Trixie, x86-64) tai vastaavassa kontissa, jotta käyttöliittymä linkittyy kohdejärjestelmän kirjastoihin. Rakentaminen vaatii Rust 1.85:n tai uudemman sekä libadwaitan version 1.4 tai uudemman.

Asenna Debian 13:ssa (Trixie) rakennustyökalut ja aja sitten komentosarja projektin juurihakemistossa:

```sh
sudo apt update
sudo apt install build-essential cargo rustc pkg-config libgtk-4-dev libadwaita-1-dev \
  ca-certificates curl file desktop-file-utils squashfs-tools fuse3
./build.sh
```

Jos käytät esimerkiksi Arch Linuxia, voit rakentaa paketin Trixie-kontissa Podmanilla. Aja tämäkin komento projektin juurihakemistossa:

```sh
podman run --rm -v "$PWD:/src" -w /src docker.io/library/debian:trixie \
  bash -ec '
    apt-get update
    apt-get install -y --no-install-recommends \
      build-essential cargo rustc pkg-config libgtk-4-dev libadwaita-1-dev \
      ca-certificates curl file desktop-file-utils squashfs-tools
    APPIMAGE_EXTRACT_AND_RUN=1 ./build.sh
  '
```

`build.sh` kääntää käyttöliittymän `Cargo.lock`-tiedostossa lukituilla riippuvuuksilla. Se lataa Tailscalen, `appimagetool`-työkalun ja AppImagen ajoympäristön ennalta määritetyt versiot ja tarkistaa niiden SHA-256-tarkistussummat. Se rakentaa paketin hakemiston `toggle-ts.AppDir/` väliaikaisesta kopiosta eikä käynnistä sovellusta. Projektin juurihakemistossa olevia vanhoja AppImage-tiedostoja tai purettuja riippuvuuksia ei käytetä.

Onnistuneen rakennuksen lopussa näkyy `Built dist/toggle-ts-x86_64.AppImage`.

### Rakentaminen GitHub Actionsissa

Työnkulku `.github/workflows/build-appimage.yml` rakentaa paketin Debian Trixie -kontissa, kun `master`-haaraan työnnetään muutoksia. Voit myös käynnistää sen käsin GitHubissa: **Actions → Build AppImage (Debian Trixie) → Run workflow**. Lataa onnistuneen ajon **Artifacts**-osiosta `toggle-ts-Trixie-x86_64`, joka sisältää `toggle-ts-x86_64.AppImage`-tiedoston. Työnkulku ei käynnistä sovellusta eikä julkaise GitHub Releasea.

## Käyttö Debianissa

AppImage sisältää käyttöliittymän, mutta käyttää Debian 13 -kohdekoneen GTK 4- ja libadwaita-kirjastoja (`libgtk-4-1` ja `libadwaita-1-0`). Kohdekoneelle ei tarvitse asentaa Rustia. Lisäksi tarvitaan AppImage/FUSE-tuki, `flock`-komento paketista `util-linux` sekä selain kirjautumista varten.

Siirrä `dist/toggle-ts-x86_64.AppImage` Debian-kohdekoneelle ja aja seuraavat komennot samassa hakemistossa kuin tiedosto:

```sh
chmod +x toggle-ts-x86_64.AppImage
./toggle-ts-x86_64.AppImage
```

Jos haluat käyttää sovellusta ilman graafista käyttöliittymää, aja `./toggle-ts-x86_64.AppImage --cli`. Katkaise yhteys painamalla Ctrl+C. Päätetila ei tarvitse GTK 4:ää eikä libadwaitaa.

Tailscalen tila ja lokit tallennetaan hakemistoon `${XDG_DATA_HOME:-$HOME/.local/share}/ts-vpn`. Älä jaa tätä hakemistoa. Jos olet käyttänyt vanhempaa versiota, saatat joutua kirjautumaan uudelleen.

## Julkaiseminen

Älä lisää rakennettuja paketteja tai ladattuja binääritiedostoja Gitiin. Testaa sovellus Debianissa ja tarkista pakettiin sisältyvien osien jakeluehdot. Liitä sitten julkaisuun `dist/toggle-ts-x86_64.AppImage` ja sen SHA-256-tarkistussumma.
