# Fase Um — Identificação do hardware

Data: 2026-11-28. Somente leitura; nenhum comando de configuração enviado.

## Relatório de diagnóstico (preenchido)

```text
M808 Hardware Diagnostic

Manufacturer:        Holtek Semiconductor, Inc. ( USB Register ) — string iManufacturer = 0 (vazia)
Product (USB):       USB Gaming Mouse (iProduct = 2)
Product (comercial): Redragon Storm M808 — por relato do usuário; NÃO confirmado por string USB
VID:                 0x04D9
PID:                 0xFC5F
Revision (bcdDevice): 0x0120 (USB device release number — NÃO é firmware)
Serial:              indisponível (iSerial = 0; ID_SERIAL = "04d9_USB_Gaming_Mouse" sintético do udev)
Firmware:            indisponível — nenhuma interface/relatório de versão identificado até aqui
USB Path:            pci0000:00/0000:00:14.0/usb1/1-2 (Bus 001, Device 002, porta 1-2)
Interfaces:          3 (HID boot mouse / HID boot keyboard / HID vendor-defined)
Endpoints:           0x81 IN Int 8B 1ms (IF0); 0x82 IN Int 8B 2ms (IF1); 0x83 IN Int 8B 4ms (IF2)
                     NENHUM endpoint OUT — escrita deve ser por HID Feature Report via control transfer
HID Report IDs (IF2): 0x01 IN(2×16-bit), 0x02 Feature(15B), 0x03 Feature(63B),
                     0x04 Feature(255B), 0x05 Feature(1023B), 0x06 Feature(2047B),
                     0x07 IN(7B), 0x08 IN(7B)
Configuration Interface: Interface 2 (página de uso 0xFFA0 — vendor-defined)
Permission Status:    RESOLVIDO em 2026-11-28: regra udev restrita a 04d9:fc5f
                     (GROUP=wheel, MODE=0660, TAG+=uaccess) → hidraw0..2 = root:wheel 0660;
                     usuário tem leitura/escrita. Antes: root:root 0600 / usbfs 0664
Driver:               hid-generic (as 3 interfaces); sem driver específico carregado
Communication Status: GET_REPORT testado (somente leitura) — dispositivo respondeu
                     8 bytes no formato 08 LO HI LEN 00 fa fa; SET_REPORT nunca enviado
Capabilities:         não confirmadas localmente (ver matriz de capacidades)
Unknown Fields:       report IDs 0x04/0x05/0x06 (tamanhos grandes), reports IN 0x07/0x08,
                     semântica exata dos bytes de configuração, número real de botões remapeáveis,
                     existência/quantidade de memória onboard, DPI máximo, sensor, effects
```

## Evidências

### Identidade USB

`lsusb`:

```text
Bus 001 Device 002: ID 04d9:fc5f Holtek Semiconductor, Inc. USB Gaming Mouse
```

`usb-devices`:

```text
T:  Bus=01 Lev=01 Prnt=01 Port=01 Cnt=02 Dev#=  2 Spd=12   MxCh= 0
D:  Ver= 2.00 Cls=00(>ifc ) Sub=00 Prot=00 MxPS= 8 #Cfgs=  1
P:  Vendor=04d9 ProdID=fc5f Rev=01.20
S:  Product=USB Gaming Mouse
C:  #Ifs= 3 Cfg#= 1 Atr=a0 MxPwr=100mA
I:  If#= 0 Alt= 0 #EPs= 1 Cls=03(HID  ) Sub=01 Prot=02 Driver=usbhid
E:  Ad=81(I) Atr=03(Int.) MxPS=   8 Ivl=1ms
I:  If#= 1 Alt= 0 #EPs= 1 Cls=03(HID  ) Sub=01 Prot=01 Driver=usbhid
E:  Ad=82(I) Atr=03(Int.) MxPS=   8 Ivl=2ms
I:  If#= 2 Alt= 0 #EPs= 1 Cls=03(HID  ) Sub=00 Prot=00 Driver=usbhid
E:  Ad=83(I) Atr=03(Int.) MxPS=   8 Ivl=4ms
```

`lsusb -v` confirma: `bcdUSB 2.00`, `bMaxPacketSize0 8`, `bcdDevice 1.20`, `iManufacturer 0`, `iProduct 2`, `iSerial 0`, bus-powered, Remote Wakeup, `MaxPower 100mA`. Tamanhos de report descriptor: 67 bytes (IF0), 47 bytes (IF1), 106 bytes (IF2).

### Dispositivos HID e nós

```text
/sys/bus/hid/devices/0003:04D9:FC5F.0001 → hidraw0  (driver hid-generic)
/sys/bus/hid/devices/0003:04D9:FC5F.0002 → hidraw1  (driver hid-generic)
/sys/bus/hid/devices/0003:04D9:FC5F.0003 → hidraw2  (driver hid-generic)
```

`hidraw3` pertence ao touchpad ELAN (`04F3:30A0`) — **não** é o mouse.

### Report descriptor da interface de configuração (IF2)

Decodificação resumida:

| Report ID | Tipo | Tamanho de dados | Uso | Interpretação |
|---|---|---|---|---|
| 0x01 | Input | 2 × 16 bit | Consumer Control (`0x0C/0x01`) | provavelmente eventos de mídia |
| 0x02 | **Feature** | 15 bytes | Vendor `0xFFA0/0x02` | canal de configuração (16 bytes no ar incluindo ID) |
| 0x03 | **Feature** | 63 bytes | Vendor `0xFFA0/0x03` | blob maior de configuração (64 bytes no ar) |
| 0x04 | Feature | 255 bytes | Vendor `0xFFA0/0x04` | não investigado |
| 0x05 | Feature | 1023 bytes | Vendor `0xFFA0/0x05` | não investigado |
| 0x06 | Feature | 2047 bytes | Vendor `0xFFA0/0x06` | não investigado |
| 0x07 | Input | 7 bytes | Vendor `0xFFA0/0x07` | não investigado |
| 0x08 | Input | 7 bytes | Vendor `0xFFA0/0x08` | não investigado |

O dump completo está em `docs/evidencias/report-descriptors.md`.

### Permissões

```text
crw------- 1 root root 243, 0 /dev/hidraw0
crw------- 1 root root 243, 1 /dev/hidraw1
crw------- 1 root root 243, 2 /dev/hidraw2
crw-rw-r-- 1 root root 189, 1 /dev/bus/usb/001/002
```

Grupos do usuário `barg`: `barg sys network nopasswdlogin rfkill users video storage lp audio wheel`.
**Conclusão:** não há grupo que conceda escrita. `TAG+="uaccess"` ou regra restrita serão necessários antes de qualquer escrita.

## Ressalvas obrigatórias (Regra 1 — não inventar suporte)

1. O dispositivo **não se identifica como M808** no barramento. "USB Gaming Mouse" é o único produto informado. A atribuição comercial é externa (usuário + tabela do `mouse_m908`).
2. `bcdDevice = 0x0120` é a revisão do dispositivo USB. **Não** é uma versão de firmware e não deve ser exibida como tal.
3. Não há número de série real. O `ID_SERIAL` do udev é sintético (`04d9_USB_Gaming_Mouse`).
4. Nenhuma leitura de configuração foi feita: não sabemos quantos perfis, DPI, botões ou efeitos este exemplar específico expõe.
5. Três projetos independentes associam `04d9:fc5f` ao M808/M998-RGB, mas dois deles classificam o suporte como **genérico/não testado** e um o classifica como "implementado, aguardando testador". Portanto o protocolo é **hipótese fundamentada**, não confirmação neste hardware.

## Ferramenta de diagnóstico própria

Criada e validada em 2026-11-28: `tools/m808-control-diag/` (Rust, sem dependências, 5 testes OK). Resultados em `docs/05-validacao-leitura.md` e `docs/evidencias/diag-initial.{txt,json}`.
