# m808-control-diag

Utilitário **somente leitura** de diagnóstico do Redragon Storm M808 (`04d9:fc5f`).

## O que faz

- Varre `/sys/bus/hid/devices` por `04d9:fc5f`.
- Lista as 3 interfaces HID e seus nós `hidraw`, driver, permissões e TAGS udev.
- Lê o report descriptor de cada nó via `HIDIOCGRDESC`.
- Identifica a interface com página vendor-defined `0xffa0`.
- Decodifica os **Feature Reports** declarados no descritor (ID, payload).
- Emite `GET_REPORT` (`HIDIOCGFEATURE`) **apenas** para os Feature Reports declarados.
- Exporta TXT e JSON.

## O que NÃO faz

- Não envia `SET_REPORT`, nem `02 f5`, nem `f3`, nem `f1`.
- Não escreve arquivos no dispositivo.
- Não altera configuração do mouse.
- Não executa como root.

## Compilar

```sh
cd tools/m808-control-diag
cargo build --release
cargo test --release
```

Sem dependências externas — compila offline. Rust 1.100 verificado.

## Uso

```sh
./target/release/m808-control-diag \
  --txt ../../docs/evidencias/diag-initial.txt \
  --json ../../docs/evidencias/diag-initial.json

./target/release/m808-control-diag --check-perms
```

Códigos de saída: `0` = ok (ou leitura concluída com avisos), `2` = mouse não encontrado, `3` = permissão negada (`--check-perms`).

## Situação atual neste ambiente

A regra udev restrita já foi instalada: `/dev/hidraw0..2` = `660 root:wheel`.
`TAG+="uaccess"` sozinho não criou ACL neste CachyOS, por isso a regra usa
`GROUP="wheel", MODE="0660"` (o usuário já pertence a `wheel`).

O diagnóstico completo (`--probe-sequence`) confirma:

- `hidraw2` é a interface `0xffa0`, com 106 bytes de descritor (lido do sysfs;
  o ioctl `HIDIOCGRDESC` retorna `size=0` neste kernel).
- Feature reports declarados: IDs `0x02`–`0x06` (15/63/255/1023/2047 bytes).
- Todo `GET_REPORT` responde **8 bytes** no formato `ID 08 LO HI LEN 00 fa fa`,
  com `LO` avançando de 8 em 8 — assinatura do protocolo Holtek/RDCfg.
- Com a flag `--read-active-profile` (autorizada pelo usuário), o CLI salva um backup em `~/.config/m808-control/backups/`, abre sessão (`02 f5 00`), envia **um** `f2` lendo 1 byte em `0x2c`, fecha a sessão e valida a resposta. Resultado obtido: `02 08 2c 60 01 00 fa fa 00` → perfil ativo = 1. Protocolo `f2` confirmado neste mouse.
- `--read-config` lê (somente `f2`) polling, estágio e 5 valores DPI, bloco RGB e 11 slots de botão. Resultado: polling gravado 1000 Hz, DPI 1200/800/1400/1600/800, RGB `#ff0000` brilho 3, 9 botões reconhecidos e 1 slot desconhecido.
- Nenhuma configuração (`f3`/`f1`) foi escrita.

Os 5 testes unitários passam, incluindo um que usa o descritor real e valida os
tamanhos declarados dos reports 0x02–0x06.
