# Maintainer: sokoltv <sokol.tv@icloud.com>
pkgname=amneziawg-gui
_reponame=amneziawg-rust-gui
pkgver=0.1.4
pkgrel=1
pkgdesc="GTK4 GUI client for AmneziaWG on Linux"
arch=('x86_64' 'aarch64')
url="https://github.com/sokoltv/amneziawg-rust-gui"
license=('MIT')
depends=(
    'gtk4'
    'polkit'
    'iproute2'
    'amneziawg-tools'
    'amneziawg-go'
    'hicolor-icon-theme'
)
makedepends=('cargo')
source=("${pkgname}-${pkgver}.tar.gz::${url}/archive/refs/tags/${pkgver}.tar.gz")
sha256sums=('5cc6f507edd95f762e47615d2a19aee595e0e008961705580fc85464f15224e1')

prepare() {
    cd "$srcdir/${_reponame}-${pkgver}"
    export RUSTUP_TOOLCHAIN=stable
    cargo fetch --locked --target host-tuple
}

build() {
    cd "$srcdir/${_reponame}-${pkgver}"
    export RUSTUP_TOOLCHAIN=stable
    export CARGO_TARGET_DIR=target
    export CFLAGS+=" -ffat-lto-objects"
    cargo build --frozen --release
}

package() {
    cd "$srcdir/${_reponame}-${pkgver}"
    install -Dm755 "target/release/${pkgname}" "$pkgdir/usr/bin/${pkgname}"
    install -Dm644 "packaging/${pkgname}.desktop" "$pkgdir/usr/share/applications/${pkgname}.desktop"
    install -Dm644 "src/assets/amneziawg-gui.png" "$pkgdir/usr/share/icons/hicolor/512x512/apps/${pkgname}.png"
    install -Dm644 "LICENSE.md" "$pkgdir/usr/share/licenses/${pkgname}/LICENSE.md"
}
