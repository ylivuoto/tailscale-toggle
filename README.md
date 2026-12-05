# toggle-ts

**toggle-ts** on Debian 13 Trixielle (x86-64) tarkoitettu Tailscale-AppImage. Se käynnistää Tailscalen käyttäjätilassa, joten järjestelmään ei tarvitse asentaa tai ottaa käyttöön erillistä `tailscaled`-palvelua.

Graafinen käyttöliittymä on tehty Rustilla, GTK 4:llä ja libadwaitalla. Yhteys muodostetaan ja katkaistaan yhdellä kytkimellä. Sovellus näyttää myös Tailscalen IPv4-osoitteen ja avaa tarvittaessa kirjautumissivun selaimessa. Ikkunan sulkeminen katkaisee yhteyden.

## Käyttö

Lataa `toggle-ts-x86_64.AppImage` projektin GitHub-julkaisun **Assets**-osiosta, anna tiedostolle suoritusoikeus ja käynnistä se:

```sh
chmod +x toggle-ts-x86_64.AppImage
./toggle-ts-x86_64.AppImage
```

AppImage on tarkoitettu 64-bittiselle Debian 13:lle. Kohdekoneessa tarvitaan:

- GTK 4 (`libgtk-4-1`)
- libadwaita (`libadwaita-1-0`)
- AppImage/FUSE-tuki
- `flock` paketista `util-linux`
- selain Tailscaleen kirjautumista varten

Rustia tai järjestelmänlaajuista Tailscale-asennusta ei tarvita.

Jos FUSE ei ole käytettävissä, sovelluksen voi käynnistää purkutilassa:

```sh
APPIMAGE_EXTRACT_AND_RUN=1 ./toggle-ts-x86_64.AppImage
```

### Komentorivikäyttö

Sovellusta voi käyttää myös ilman graafista käyttöliittymää:

```sh
./toggle-ts-x86_64.AppImage --cli
```

Katkaise yhteys painamalla Ctrl+C. Komentorivitila ei tarvitse GTK 4:ää eikä libadwaitaa.

Tailscalen tila ja lokit tallennetaan hakemistoon:

```text
${XDG_DATA_HOME:-$HOME/.local/share}/ts-vpn
```

Hakemisto voi sisältää tunnistautumiseen liittyviä tietoja, joten sitä ei pidä jakaa muille. Vanhemmasta versiosta päivittämisen jälkeen Tailscaleen voi joutua kirjautumaan uudelleen.

## Rakentaminen lähdekoodista

Paketti kannattaa rakentaa Debian 13:ssa tai Debian Trixie -kontissa, jotta käyttöliittymä linkittyy kohdejärjestelmän kirjastoihin. Rakentaminen vaatii Rust 1.85:n tai uudemman sekä libadwaitan version 1.4 tai uudemman.

Asenna rakennustyökalut Debian 13:ssa ja suorita `build.sh` projektin juurihakemistossa:

```sh
sudo apt update
sudo apt install build-essential cargo rustc pkg-config libgtk-4-dev libadwaita-1-dev \
  ca-certificates curl file desktop-file-utils squashfs-tools fuse3
./build.sh
```

Valmis tiedosto luodaan polkuun:

```text
dist/toggle-ts-x86_64.AppImage
```

`build.sh` käyttää `Cargo.lock`-tiedostossa lukittuja Rust-riippuvuuksia. Se lataa ennalta määritetyt versiot Tailscalesta, `appimagetool`-työkalusta ja AppImagen ajoympäristöstä sekä tarkistaa latausten SHA-256-tarkistussummat. Rakennus tehdään väliaikaisessa hakemistossa, eikä komentosarja käytä projektihakemistossa mahdollisesti olevia vanhoja AppImage-tiedostoja tai purettuja riippuvuuksia.

### Rakentaminen Podmanilla

Muissa Linux-jakeluissa paketin voi rakentaa Debian Trixie -kontissa:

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

## GitHub Actions ja julkaisut

Työnkulku `.github/workflows/build-appimage.yml` rakentaa AppImagen Debian Trixie -kontissa automaattisesti vain silloin, kun GitHubiin työnnetään `v`-alkuinen tagi. Tagin pitää osoittaa `main`-haarassa olevaan commitiin. Työnkulun voi käynnistää myös käsin GitHubissa kohdasta **Actions → Build AppImage (Debian Trixie) → Run workflow**.

Onnistuneen ajon **Artifacts**-osioon tallennetaan artefakti `toggle-ts-Trixie-x86_64`, joka sisältää:

- `toggle-ts-x86_64.AppImage`
- `toggle-ts-x86_64.AppImage.sha256`

Pelkkä commitin työntäminen `main`-haaraan ei käynnistä työnkulkua. GitHub-julkaisu luodaan työntämällä `v`-alkuinen tagi, esimerkiksi:

```sh
git tag v0.1.0
git push origin v0.1.0
```

Tagin työnkulku luo vastaavan GitHub-julkaisun ja lisää AppImagen sekä sen SHA-256-tarkistussumman julkaisun **Assets**-osioon. Sovellus kannattaa testata Debian 13:ssa ennen julkaisutagin luomista.
