# AmneziaWG GUI

*Графический интерфейс на Rust и GTK4 для управления подключениями AmneziaWG в Linux*.

---

## Системные требования

Установите официальную реализацию протокола из репозитория [amnezia-vpn/amneziawg-go](https://github.com/amnezia-vpn/amneziawg-go):

* **Arch Linux / CachyOS (через AUR):**
  ```bash
    $ paru -S amneziawg-go
    # или с помощью yay:
    $ yay -S amneziawg-go
  ```

* **Другие дистрибутивы (ручная сборка из исходников):**
  Убедитесь, что у вас установлена актуальная версия компилятора `go` и утилита `make`, затем выполните:
  ```bash
    $ git clone https://github.com/amnezia-vpn/amneziawg-go
    $ cd amneziawg-go
    $ make
  ```

---

## Способ 1: Запуск из готового архива (Рекомендуемый)

Если вы не хотите компилировать программу самостоятельно, скачайте готовую сборку:

1. Перейдите в раздел **[Releases](https://github.com/sokoltv/amneziawg-rust-gui/releases)** этого репозитория.
2. Скачайте последний архив для вашей архитектуры (например, `имя-архива-linux-x86_64.tar.gz`).
3. Распакуйте архив в удобную папку через файловый менеджер или терминал:
   ```bash
    $ tar -xzvf имя-архива-linux-x86_64.tar.gz
    $ cd имя-папки
   ```
4. Выдайте права на выполнение (если они не сохранились при распаковке) и запустите программу:
   ```bash
    $ chmod +x имя_исполняемого_файла
    $ ./имя_исполняемого_файла
   ```
   *(Примечание: для создания сетевых интерфейсов программе требуются права суперпользователя).*

---

## Способ 2: Сборка из исходного кода

Если вы хотите собрать проект самостоятельно:

### 1. Установите зависимости для сборки
Вам понадобится инструментарий **Rust** (`cargo` и `rustc`), а также пакеты разработки **GTK4** и **libadwaita** (если используется):

* **Arch Linux / CachyOS:**
  ```bash
    $ sudo pacman -S rust gtk4 base-devel
  ```
* **Ubuntu / Debian:**
  ```bash
    $ sudo apt update && sudo apt install cargo rustc libgtk-4-dev build-essential
  ```
* **Fedora:**
  ```bash
    $ sudo dnf install cargo rust gtk4-devel gcc
  ```

### 2. Склонируйте репозиторий и скомпилируйте проект
```bash
    $ git clone https://github.com/sokoltv/amneziawg-rust-gui.git
    $ cd amneziawg-rust-gui
    $ cargo build --release
```

### 3. Запустите программу
После завершения компиляции готовый исполняемый файл появится в папке `target/release/`:
```bash
    $ ./target/release/имя_исполняемого_файла
```
