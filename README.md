# AmneziaWG GUI

[English](#english) | [Русский](#русский)

---

## English

*Native Linux GUI client for managing AmneziaWG tunnels, written in Rust and GTK4.*

### Features
- Import, edit, and delete `.conf` tunnel configurations (`~/.config/amneziawg-gui/`)
- Start and stop tunnels using `awg-quick` with `amneziawg-go` via `pkexec`
- View interface/peer details and manually refresh handshake & traffic stats
- Minimize to system tray (`StatusNotifierItem`) with desktop notifications

### Requirements

Before running **AmneziaWG GUI**, install the AmneziaWG protocol implementation (`amneziawg-go`) and CLI tools (`amneziawg-tools`), plus `polkit` (`pkexec`), `iproute2`, and `gtk4`:

* **Arch Linux / CachyOS:**
  ```bash
  paru -S amneziawg-go amneziawg-tools
  # or with yay:
  yay -S amneziawg-go amneziawg-tools
  ```
  *(Other dependencies — `gtk4`, `polkit`, `iproute2`, `hicolor-icon-theme` — are installed automatically by `pacman` if you use Method 1 below.)*

* **Ubuntu / Debian (dependencies + build AmneziaWG from source):**
  ```bash
  sudo apt update && sudo apt install -y git golang-go make build-essential libgtk-4-0 policykit-1 iproute2

  git clone https://github.com/amnezia-vpn/amneziawg-go
  cd amneziawg-go
  make
  sudo make install
  cd ..

  git clone https://github.com/amnezia-vpn/amneziawg-tools
  cd amneziawg-tools/src
  make
  sudo make install
  ```

* **Fedora (dependencies + build AmneziaWG from source):**
  ```bash
  sudo dnf install -y git golang make gcc gtk4 polkit iproute

  git clone https://github.com/amnezia-vpn/amneziawg-go
  cd amneziawg-go
  make
  sudo make install
  cd ..

  git clone https://github.com/amnezia-vpn/amneziawg-tools
  cd amneziawg-tools/src
  make
  sudo make install
  ```

---

### Method 1: Arch Linux / CachyOS Package (`.pkg.tar.zst`)

Recommended for Arch-based distributions. Installs the binary, application menu entry, and icon cleanly via `pacman`:

1. Make sure `amneziawg-go` and `amneziawg-tools` are installed (see [Requirements](#requirements)).
2. Go to **[Releases](https://github.com/sokoltv/amneziawg-rust-gui/releases)** and download `amneziawg-gui-<version>-x86_64.pkg.tar.zst`.
3. Install the package from the download directory:
   ```bash
   sudo pacman -U amneziawg-gui-*.pkg.tar.zst
   ```
4. To uninstall later:
   ```bash
   sudo pacman -R amneziawg-gui
   ```

---

### Method 2: Prebuilt Binary (`amneziawg-gui.tar.gz`)

Recommended for Ubuntu, Debian, Fedora, and other distributions:

1. Go to the **[Releases](https://github.com/sokoltv/amneziawg-rust-gui/releases)** page.
2. Download `amneziawg-gui.tar.gz` from the latest release.
3. Extract the archive and make the binary executable:
   ```bash
   tar -xzvf amneziawg-gui.tar.gz
   chmod +x amneziawg-gui
   ```
4. Run the application:
   ```bash
   ./amneziawg-gui
   ```
   *(Optional: move it to `~/.local/bin/amneziawg-gui` or `/usr/local/bin/amneziawg-gui` so it can be launched from anywhere.)*

> **Note:** Run the GUI as your normal desktop user — administrative privileges are requested automatically via `pkexec` only when activating/deactivating a tunnel or updating stats.

---

### Method 3: Build from Source

#### 1. Install build dependencies
You need an up-to-date **Rust** toolchain (recommended via [rustup](https://rustup.rs/), since distribution packages like Ubuntu/Debian `apt` often ship older `rustc` versions) and **GTK4** development headers:

* **Arch Linux / CachyOS:**
  ```bash
  sudo pacman -S --needed rust gtk4 base-devel pkgconf
  ```
* **Ubuntu / Debian:**
  ```bash
  sudo apt update && sudo apt install -y curl libgtk-4-dev build-essential pkg-config
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
* **Fedora:**
  ```bash
  sudo dnf install -y curl gtk4-devel gcc pkgconf-pkg-config
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

#### 2. Clone and build
```bash
git clone https://github.com/sokoltv/amneziawg-rust-gui.git
cd amneziawg-rust-gui
cargo build --release
```

#### 3. Run or install
Run directly from `target/release/`:
```bash
./target/release/amneziawg-gui
```

Optional system-wide installation (binary + desktop entry + launcher icon):
```bash
sudo install -Dm755 target/release/amneziawg-gui /usr/local/bin/amneziawg-gui
sudo install -Dm644 packaging/amneziawg-gui.desktop /usr/share/applications/amneziawg-gui.desktop
sudo install -Dm644 src/assets/amneziawg-gui.png /usr/share/icons/hicolor/512x512/apps/amneziawg-gui.png
```

---

## Русский

*Нативный графический клиент на Rust и GTK4 для управления подключениями AmneziaWG в Linux.*

### Возможности
- Импорт, редактирование и удаление конфигов `.conf` (`~/.config/amneziawg-gui/`)
- Включение и выключение туннелей через `awg-quick` + `amneziawg-go` с запросом прав через `pkexec`
- Просмотр параметров интерфейса/пира и ручное обновление статистики рукопожатия и трафика
- Сворачивание в системный трей (`StatusNotifierItem`) с уведомлениями

### Системные требования

Перед запуском **AmneziaWG GUI** установите реализацию протокола `amneziawg-go`, утилиты `amneziawg-tools` (`awg`, `awg-quick`), а также `polkit` (`pkexec`), `iproute2` и `gtk4`:

* **Arch Linux / CachyOS:**
  ```bash
  paru -S amneziawg-go amneziawg-tools
  # или с помощью yay:
  yay -S amneziawg-go amneziawg-tools
  ```
  *(Остальные зависимости — `gtk4`, `polkit`, `iproute2`, `hicolor-icon-theme` — `pacman` подтянет автоматически при установке через способ 1.)*

* **Ubuntu / Debian (зависимости + сборка AmneziaWG из исходников):**
  ```bash
  sudo apt update && sudo apt install -y git golang-go make build-essential libgtk-4-0 policykit-1 iproute2

  git clone https://github.com/amnezia-vpn/amneziawg-go
  cd amneziawg-go
  make
  sudo make install
  cd ..

  git clone https://github.com/amnezia-vpn/amneziawg-tools
  cd amneziawg-tools/src
  make
  sudo make install
  ```

* **Fedora (зависимости + сборка AmneziaWG из исходников):**
  ```bash
  sudo dnf install -y git golang make gcc gtk4 polkit iproute

  git clone https://github.com/amnezia-vpn/amneziawg-go
  cd amneziawg-go
  make
  sudo make install
  cd ..

  git clone https://github.com/amnezia-vpn/amneziawg-tools
  cd amneziawg-tools/src
  make
  sudo make install
  ```

---

### Способ 1: Пакет для Arch Linux / CachyOS (`.pkg.tar.zst`)

Рекомендуемый способ для Arch-подобных систем — программа, ярлык в меню приложений и иконка устанавливаются штатно через `pacman`:

1. Убедитесь, что установлены `amneziawg-go` и `amneziawg-tools` (см. [Системные требования](#системные-требования)).
2. Перейдите в раздел **[Releases](https://github.com/sokoltv/amneziawg-rust-gui/releases)** и скачайте файл `amneziawg-gui-<версия>-x86_64.pkg.tar.zst`.
3. В папке со скачанным файлом выполните:
   ```bash
   sudo pacman -U amneziawg-gui-*.pkg.tar.zst
   ```
4. Для удаления программы:
   ```bash
   sudo pacman -R amneziawg-gui
   ```

---

### Способ 2: Готовый бинарник (`amneziawg-gui.tar.gz`)

Подходит для Ubuntu, Debian, Fedora и других дистрибутивов:

1. Перейдите в раздел **[Releases](https://github.com/sokoltv/amneziawg-rust-gui/releases)** этого репозитория.
2. Скачайте архив `amneziawg-gui.tar.gz` из последнего релиза.
3. Распакуйте архив и при необходимости выдайте права на выполнение:
   ```bash
   tar -xzvf amneziawg-gui.tar.gz
   chmod +x amneziawg-gui
   ```
4. Запустите программу:
   ```bash
   ./amneziawg-gui
   ```
   *(По желанию можно перенести файл в `~/.local/bin/amneziawg-gui` или `/usr/local/bin/amneziawg-gui` для запуска из любого места.)*

> **Примечание:** Запускайте приложение от обычного пользователя — пароль суперпользователя программа запросит сама через `pkexec` только при включении/выключении туннеля или обновлении статистики.

---

### Способ 3: Сборка из исходного кода

#### 1. Установите зависимости для сборки
Вам понадобится актуальный инструментарий **Rust** (на Ubuntu/Debian рекомендуется ставить через [rustup](https://rustup.rs/), так как в системных репозиториях часто лежит устаревший `rustc`) и пакеты разработки **GTK4**:

* **Arch Linux / CachyOS:**
  ```bash
  sudo pacman -S --needed rust gtk4 base-devel pkgconf
  ```
* **Ubuntu / Debian:**
  ```bash
  sudo apt update && sudo apt install -y curl libgtk-4-dev build-essential pkg-config
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
* **Fedora:**
  ```bash
  sudo dnf install -y curl gtk4-devel gcc pkgconf-pkg-config
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

#### 2. Склонируйте репозиторий и скомпилируйте проект
```bash
git clone https://github.com/sokoltv/amneziawg-rust-gui.git
cd amneziawg-rust-gui
cargo build --release
```

#### 3. Запустите или установите в систему
Запуск собранного бинарника напрямую:
```bash
./target/release/amneziawg-gui
```

Установка в систему с добавлением ярлыка и иконки в меню приложений (по желанию):
```bash
sudo install -Dm755 target/release/amneziawg-gui /usr/local/bin/amneziawg-gui
sudo install -Dm644 packaging/amneziawg-gui.desktop /usr/share/applications/amneziawg-gui.desktop
sudo install -Dm644 src/assets/amneziawg-gui.png /usr/share/icons/hicolor/512x512/apps/amneziawg-gui.png
```