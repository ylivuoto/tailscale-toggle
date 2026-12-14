# toggle-ts

**toggle-ts** on Debian 13 Trixielle (x86-64) tarkoitettu Tailscale-AppImage. Oletuksena se käynnistää Tailscalen eristetyssä userspace-tilassa, joten järjestelmään ei tarvitse asentaa tai ottaa käyttöön erillistä `tailscaled`-palvelua. Tukihenkilön koneella sovellus voidaan konfiguroida admin-tilaan, jolloin Tailnet näkyy suoraan käyttöjärjestelmälle ja tavalliset SSH- ja RustDesk-yhteydet toimivat Tailscale-IP-osoitteisiin.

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
- admin-tilassa lisäksi `pkexec` ja toimiva polkit-tunnistautumisagentti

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

### Asiakas- ja admin-tila

Asiakaskoneella erillistä konfiguraatiota ei tarvita. Tailscale toimii userspace-tilassa eikä lisää Tailnet-reittejä käyttöjärjestelmän verkkopinoon. Sovellus julkaisee Tailnetiin TCP-välitykset paikallisille RustDesk- (`127.0.0.1:21118`) ja SSH-palveluille (`127.0.0.1:22`) Tailscale Serven kautta.

Tukihenkilön koneella admin-tila otetaan käyttöön minimaalisella konfiguraatiolla:

```yaml
admin: true
```

Konfiguraatio etsitään tässä järjestyksessä:

1. `TOGGLE_TS_CONFIG`-ympäristömuuttujan osoittama tiedosto
2. `${XDG_CONFIG_HOME:-$HOME/.config}/toggle-ts/config`
3. AppImagen vieressä oleva `toggle-ts-admin.conf`
4. `/etc/toggle-ts/config`

Käyttäjäympäristössä tiedoston voi siis asentaa ilman `/etc`-hakemiston muokkaamista:

```sh
mkdir -p ~/.config/toggle-ts
install -m 600 toggle-ts-admin.conf ~/.config/toggle-ts/config
```

Vaihtoehtoisesti `toggle-ts-admin.conf` voidaan sijoittaa samaan hakemistoon AppImagen kanssa.

Admin-tila pyytää käynnistettäessä järjestelmänvalvojan oikeudet polkitin kautta. Se luo normaalin `tailscale0`-verkkoliitännän ja käyttöjärjestelmän reitit. Tämän jälkeen esimerkiksi seuraavat toimivat suoraan ilman socket- tai proxy-asetuksia:

```sh
ssh käyttäjä@100.x.x.x
# RustDeskissa kohteeksi asiakkaan 100.x.x.x-osoite
```

Admin-tilan tila säilytetään hakemistossa `/var/lib/toggle-ts/<uid>`. Yhteys ja väliaikainen järjestelmätason `tailscaled` suljetaan, kun sovelluksen yhteys katkaistaan. Admin-tilaa ei pidä ottaa käyttöön asiakaskoneella.

### Tailscale-komennot ja SSH userspace-tilassa

Kun yhteys on käynnissä graafisessa käyttöliittymässä tai `--cli`-tilassa, AppImagen sisäistä Tailscale-komentoa voi käyttää saman käyttäjätilan socketin kautta:

```sh
./toggle-ts-x86_64.AppImage --tailscale status
./toggle-ts-x86_64.AppImage --tailscale ping 100.x.x.x
```

`--tailscale` ei käynnistä uutta `tailscaled`-prosessia. Se välittää komennon jo käynnissä olevalle toggle-ts-istunnolle. Istunnon voi sulkea turvallisesti myös toisesta prosessista komennolla:

```sh
./toggle-ts-x86_64.AppImage --stop
```

Ilman admin-konfiguraatiota Tailscale toimii käyttäjätilassa ilman tavallista TUN-verkkolaitetta. Tällöin SSH-yhteys voidaan muodostaa `tailscale nc` -komennon kautta:

```sh
ssh -o 'ProxyCommand=~/Applications/toggle-ts-x86_64.AppImage --tailscale nc %h %p' \
  käyttäjä@100.x.x.x
```

Pysyvän SSH-pikavalinnan voi lisätä tiedostoon `~/.ssh/config`:

```sshconfig
Host tailscale-remote
    HostName 100.x.x.x
    User käyttäjä
    IdentityFile ~/.ssh/id_ed25519
    IdentitiesOnly yes
    ProxyCommand ~/Applications/toggle-ts-x86_64.AppImage --tailscale nc %h %p
```

Tämän jälkeen yhteys avataan komennolla `ssh tailscale-remote`. AppImagen polku, käyttäjätunnus, IP-osoite ja avaintiedosto pitää vaihtaa omaa ympäristöä vastaaviksi. Nykyinen `--ssh=false` jättää SSH-tunnistautumisen kohdekoneen OpenSSH-palvelimen hoidettavaksi.

Userspace-tilan Tailscale-tila ja kaikkien tilojen käyttäjäkohtaiset lokit tallennetaan hakemistoon:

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

## Julkaisut

Valmiit versiot julkaistaan projektin GitHub-julkaisuissa. Julkaisun **Assets**-osiosta voi ladata AppImagen sekä sitä vastaavan SHA-256-tarkistussumman:

- `toggle-ts-x86_64.AppImage`
- `toggle-ts-x86_64.AppImage.sha256`
- `toggle-ts-admin.conf` (vain tukihenkilön koneelle)

Latauksen eheyden voi tarkistaa samassa hakemistossa komennolla:

```sh
sha256sum --check toggle-ts-x86_64.AppImage.sha256
```
