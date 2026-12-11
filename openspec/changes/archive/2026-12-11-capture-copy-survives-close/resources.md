# Referências

- Protocolo Wayland, `wl_data_device` e `wl_data_source` (a seleção pertence à fonte; quando
  a fonte é destruída, a seleção some): https://wayland.app/protocols/wayland#wl_data_device
- Smithay, `smithay::wayland::selection::data_device` (o compositor pode pôr a sua própria
  seleção com `set_data_device_selection`): código no registro do cargo, em
  `~/.cargo/registry/src/*/smithay-*/src/wayland/selection/data_device/`.
- Código do Glove que já faz a troca de dono quando o app sai: `crates/compositor/src/clipboard.rs`
  (`clip_client_gone`, `clip_owner_gone`, `clip_offer`).
- Verificação: `wl-paste` (pacote `wl-clipboard` do Debian) na sessão oculta, apontando para o
  `WAYLAND_DISPLAY` dela.
