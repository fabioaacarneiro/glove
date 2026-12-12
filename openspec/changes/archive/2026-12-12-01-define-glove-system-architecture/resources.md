# Fontes

## No repositório (evidência do inventário)

- Estrutura e versões: `Cargo.toml`, `ui/Cargo.toml`, `.gitmodules`, `crates/apps/src/main.rs`, `crates/apps/build.rs`.
- Pacotes, ISO e repositório:
  - `glove-setup-tool.sh` (`stage()`, `build_iso()`, `login`, `grub_screen`)
  - `ci/pacotes.sh`, `ci/repositorios.sh`, `ci/iso.sh`, `ci/release.sh`
  - `.github/workflows/iso.yml`, `.github/workflows/pacotes-distros.yml`
  - `data/iso/`, `data/glove-os/`
- Boot e instalação: `crates/installer/src/motor.rs`, `data/grub/`, `data/plymouth/`, `crates/prefs/src/outros.rs`, `crates/prefs/src/tema_sistema.rs`.
- Login e sessão:
  - `data/glove-login.service`, `data/glove-login-greetd`, `data/glove-session`
  - `crates/login/src/greetd.rs`
  - `crates/compositor/src/startup.rs`, `crates/compositor/src/state.rs`
- Integração em tempo de execução:
  - `crates/compositor/src/udev.rs`, `lock.rs`, `avisos.rs`, `bandeja.rs`, `menus.rs`, `extras.rs`
  - `crates/auth/src/main.rs`, `crates/disks/src/udisks.rs`, `crates/keychain/src/secret.rs`
  - `crates/portal/src/main.rs`, `crates/power/src/lib.rs`, `crates/prefs/src/admin.rs`, `crates/prefs/src/atualizar.rs`
  - `ui/crates/config/src/lib.rs`
- Specs atuais: `openspec/specs/*/spec.md`. Roteiro: `openspec/ROADMAP-GLOVE-OS.md`, `docs/PLANO.md`.

## Referências externas (endereços conferidos em 12/12/2026, HTTP 200)

- logind D-Bus: https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.login1.html
- Travas do logind: https://systemd.io/INHIBITOR_LOCKS/
- Autostart XDG: https://specifications.freedesktop.org/autostart-spec/latest/
- Gerador de autostart do systemd: https://www.freedesktop.org/software/systemd/man/latest/systemd-xdg-autostart-generator.html
- Notificações: https://specifications.freedesktop.org/notification-spec/latest/
- StatusNotifierItem: https://www.freedesktop.org/wiki/Specifications/StatusNotifierItem/
- Secret Service: https://specifications.freedesktop.org/secret-service-spec/latest/
- Portais: https://flatpak.github.io/xdg-desktop-portal/docs/
- polkit: https://www.freedesktop.org/software/polkit/docs/latest/
- greetd: https://git.sr.ht/~kennylevinsen/greetd
- Smithay: https://smithay.github.io/smithay/smithay/
- live-build: https://live-team.pages.debian.net/live-manual/
- Secure Boot no Debian: https://wiki.debian.org/SecureBoot
- UKI: https://uapi-group.org/specifications/specs/unified_kernel_image/
- uutils coreutils: https://uutils.github.io/coreutils/
