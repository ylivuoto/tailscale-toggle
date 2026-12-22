# toggle-ts

**toggle-ts** on Debian 13 Trixielle (x86-64) tarkoitettu Tailscale-AppImage. Se käynnistää Tailscalen aina eristetyssä userspace-tilassa, joten järjestelmään ei tarvitse asentaa palvelua eikä käyttäjällä tarvitse olla sudo-oikeuksia. Tukihenkilön admin-tila avaa paikallisen SOCKS5-välityspalvelimen RustDesk- ja SSH-yhteyksiä varten.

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

Jos hakemistossa `$HOME/.local/bin` ovat suoritettavat `tailscale`- ja
`tailscaled`-tiedostot, helper käyttää niitä AppImageen pakattujen tiedostojen
sijasta. Helper vain suorittaa tiedostot eikä kirjoita `$HOME/.local`-hakemistoon.
Socket, tila ja lokit säilytetään edelleen käyttäjän omassa
`${XDG_DATA_HOME:-$HOME/.local/share}/ts-vpn`-hakemistossa. Tailscaled käynnistetään
valitsimella `--tun=userspace-networking`, joten sudoa, systemd-palvelua tai
TUN-verkkolaitetta ei tarvita.

Toisen binäärihakemiston voi valita ympäristömuuttujalla:

```sh
TOGGLE_TS_TAILSCALE_BIN_DIR=/polku/tailscale/bin ./toggle-ts-x86_64.AppImage
```

Jos ulkoisessa hakemistossa ei ole molempia ohjelmia eikä ympäristömuuttujaa ole
asetettu, helper käyttää AppImageen pakattua versiota.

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

Admin-tila ei käytä `sudo`- tai polkit-oikeuksia eikä luo TUN-verkkoliitäntää. Se avaa vain localhostiin sidotun SOCKS5-palvelimen:

```text
socks5://127.0.0.1:1055
```

Määritä tukihenkilön RustDeskissa **Settings → Network → Proxy** -osoitteeksi `socks5://127.0.0.1:1055`. Käyttäjätunnus ja salasana jätetään tyhjiksi. Tämän jälkeen RustDeskin kohteeksi voidaan antaa asiakkaan Tailscale-IP-osoite.

SSH voidaan ohjata saman välityspalvelimen kautta esimerkiksi OpenBSD:n `nc`-komennolla:

```sh
ssh -o 'ProxyCommand=nc -X 5 -x 127.0.0.1:1055 %h %p' käyttäjä@100.x.x.x
```

Koska toteutus on userspace-pohjainen, Tailnet ei näy käyttöjärjestelmän tavallisena verkkoliitäntänä. Tämä on sudo-oikeudettoman toteutuksen rajoitus.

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

Tailscalen pysyvä node-identiteetti ja käyttäjäkohtaiset lokit tallennetaan hakemistoon:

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

`build.sh` käyttää `Cargo.lock`-tiedostossa lukittuja Rust-riippuvuuksia. Se lataa AppImagen varaversioksi ennalta määritetyn Tailscale-version sekä `appimagetool`-työkalun ja AppImagen ajoympäristön ja tarkistaa latausten SHA-256-tarkistussummat. Rakennus tehdään väliaikaisessa hakemistossa, eikä komentosarja käytä projektihakemistossa mahdollisesti olevia vanhoja AppImage-tiedostoja tai purettuja riippuvuuksia.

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
