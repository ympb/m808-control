# Evidência — Descritores USB

Fonte: `lsusb -v -d 04d9:fc5f` e `usb-devices`, lidos em 2026-11-28 como usuário `barg`. `lsusb` não conseguiu ler os report descriptors (permissão de hidraw), por isso os mesmos foram obtidos via sysfs (arquivo separado).

## Device descriptor

```text
Bus 001 Device 002: ID 04d9:fc5f Holtek Semiconductor, Inc. USB Gaming Mouse
Negotiated speed: Full Speed (12Mbps)
Device Descriptor:
  bLength                18
  bDescriptorType         1
  bcdUSB               2.00
  bDeviceClass            0 [unknown]
  bDeviceSubClass         0 [unknown]
  bDeviceProtocol         0
  bMaxPacketSize0         8
  idVendor           0x04d9 Holtek Semiconductor, Inc.
  idProduct          0xfc5f USB Gaming Mouse
  bcdDevice            1.20
  iManufacturer           0
  iProduct                2 USB Gaming Mouse
  iSerial                 0
  bNumConfigurations      1
```

## Configuration descriptor

```text
Configuration Descriptor:
  bLength                 9
  bDescriptorType         2
  wTotalLength       0x0054
  bNumInterfaces          3
  bConfigurationValue     1
  iConfiguration          0
  bmAttributes         0xa0  (Bus Powered, Remote Wakeup)
  MaxPower              100mA
```

## Interfaces

| # | Classe/Sub/Prot | HID desc | Report desc | Endpoint | Transferência | Intervalo | Tamanho |
|---|---|---|---|---|---|---|---|
| 0 | `03/01/02` (boot mouse) | bcdHID 1.10, country 0 | 67 bytes | `0x81` IN | Interrupt | 1 ms | 8 bytes |
| 1 | `03/01/01` (boot keyboard) | bcdHID 1.10, country 0 | 47 bytes | `0x82` IN | Interrupt | 2 ms | 8 bytes |
| 2 | `03/00/00` (vendor) | bcdHID 1.10, country 0 | 106 bytes | `0x83` IN | Interrupt | 4 ms | 8 bytes |

## sysfs identity

```text
/sys/bus/usb/devices/1-2/idVendor     = 04d9
/sys/bus/usb/devices/1-2/idProduct    = fc5f
/sys/bus/usb/devices/1-2/product      = USB Gaming Mouse
/sys/bus/usb/devices/1-2/bcdDevice    = 0120
/sys/bus/usb/devices/1-2/serial       = (vazio)
```

## Observações

- `iSerial = 0`: não há número de série real reportado pelo dispositivo.
- `iManufacturer = 0`: o fabricante "Holtek Semiconductor" vem da base de dados USB do `lsusb`/udev, não do dispositivo.
- `bcdDevice 0x0120`: revisão do dispositivo USB — não é firmware.
- Velocidade negociada: Full Speed (12 Mbps), coerente com HID de baixa largura de banda.
- Nenhum endpoint OUT: qualquer configuração usa HID Feature Reports via `SET_REPORT`.
