# Contribuindo

Projeto independente, licenciado sob **GPL-3.0-or-later**. Contribuições são bem-vindas, mas devem respeitar as regras fundamentais do projeto.

## Regras não negociáveis

1. **Não inventar suporte.** Nenhuma opção de GUI pode existir sem evidência de que o hardware responde.
2. **Não inventar protocolos.** Comandos só entram no código se vierem de projeto existente, captura ou leitura validada neste mouse.
3. **Não modificar firmware.**
4. **Não executar comandos perigosos automaticamente.**
5. **Não executar a GUI como root.**
6. **Preservar o dispositivo:** leitura primeiro, escrita só com backup e autorização.
7. **Validar no backend**, independentemente da GUI.
8. **Não fingir sucesso:** "enviado" ≠ "confirmado".
9. **Separar estados:** real, enviado, confirmado, local, pendente, desconhecido, simulado.
10. **Mudanças incrementais**, com testes e documentação.

## Ambiente de desenvolvimento

CachyOS/Arch, Rust 1.100+, GTK4 4.24+, `pkg-config`, `libusb` (opcional), `hidraw`.

```sh
cargo build
cargo test --offline
cargo run -- --gui
```

## Antes de abrir um PR

- `cargo test` passando (atualmente 41 testes).
- Novos protocolos documentados em `docs/protocol-*.md` com evidência, riscos e status de confiança.
- Testes unitários para toda codificação/decodificação.
- Se mexer em escrita (`f3`/`f1`), explicar o backup, a reversibilidade e o comando exato.
- Atualizar `CHANGELOG.md` e a matriz de capacidades.

## Reportar problema

Inclua: modelo real do mouse, `lsusb`, `cat /sys/bus/usb/devices/*/bcdDevice`, saída de `tools/m808-control-diag --probe-sequence` e do `hyprctl version`. Não anexe capturas USB completas com dados pessoais.

## Segurança

Reporte vulnerabilidades conforme `SECURITY.md`. Não publique exploits antes de correção.
