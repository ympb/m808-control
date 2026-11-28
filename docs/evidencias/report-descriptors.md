# Evidência — HID Report Descriptors

Fonte: `/sys/bus/hid/devices/0003:04D9:FC5F.000N/report_descriptor` (permissão `-r--r--r-- root:root`), lido em 2026-11-28. Nenhum dado foi alterado.

## Interface 0 — HID boot mouse (67 bytes)

```text
00000000: 05 01 09 02 a1 01 09 01 a1 00 05 09 19 01 29 10
00000010: 15 00 25 01 75 01 95 10 81 02 05 01 09 30 09 31
00000020: 16 01 80 26 ff 7f 75 10 95 02 81 06 09 38 15 81
00000030: 25 7f 75 08 95 01 81 06 05 0c 0a 38 02 95 01 81
00000040: 06 c0 c0
```

Decodificação: página Generic Desktop / Mouse; 16 botões (usos 1..16, 1 bit cada), X/Y de 16 bits com `-128..127` lógico (0x8001..0x7fff), rodízio de 8 bits (-127..127), consumer "AC Pan" 8 bits. Endpoint associado: `0x81`, interrupt IN, 8 bytes, 1 ms.

## Interface 1 — HID boot keyboard (47 bytes)

```text
00000000: 05 01 09 06 a1 01 05 07 19 e0 29 e7 15 00 25 01
00000010: 75 01 95 08 81 02 95 01 75 08 81 01 95 06 75 08
00000020: 15 00 26 ff 00 05 07 19 00 2a ff 00 81 00 c0
```

Decodificação: página Generic Desktop / Keyboard; 8 modificadores (E0..E7), 1 byte reservado, 6 keycodes. Endpoint: `0x82`, interrupt IN, 8 bytes, 2 ms.

## Interface 2 — HID vendor-defined, página 0xFFA0 (106 bytes)

```text
00000000: 05 0c 09 01 a1 01 85 01 05 0c 19 00 2a ff 0f 15
00000010: 00 26 ff 0f 75 10 95 02 81 00 75 08 95 03 81 01
00000020: c0 06 a0 ff 09 01 a1 01 85 02 09 02 15 00 26 ff
00000030: 00 75 08 95 0f b1 02 85 03 09 03 95 3f b1 02 85
00000040: 04 09 04 95 ff b1 02 85 05 09 05 96 ff 03 b1 02
00000050: 85 06 09 06 96 ff 07 b1 02 85 07 09 07 95 07 81
00000060: 00 85 08 09 08 95 07 81 00 c0
```

### Decodificação estruturada

| Report ID | Collection | Item | Tamanho | Observação |
|---|---|---|---|---|
| 0x01 | Consumer Control (`0x0C/0x01`) | Input | `2 × 16 bits` (`0x75 0x10`, `0x95 0x02`) + `3 × 8 bits` (`0x75 0x08`, `0x95 0x03`) | `0x81 0x00` = data/array; `0x81 0x01` = const/array |
| 0x02 | Vendor `0xFFA0/0x01` | **Feature** (`0xb1 0x02`) | `15 × 8 bits` (`0x95 0x0f`) | 16 bytes no ar incluindo o ID |
| 0x03 | Vendor `0xFFA0/0x02` | **Feature** | `63 × 8 bits` (`0x95 0x3f`) | 64 bytes no ar incluindo o ID |
| 0x04 | Vendor `0xFFA0/0x03` | **Feature** | `255 × 8 bits` (`0x95 0xff`) | — |
| 0x05 | Vendor `0xFFA0/0x04` | **Feature** | `1023 × 8 bits` (`0x96 0xff 0x03`) | — |
| 0x06 | Vendor `0xFFA0/0x05` | **Feature** | `2047 × 8 bits` (`0x96 0xff 0x07`) | — |
| 0x07 | Vendor `0xFFA0/0x06` | Input | `7 × 8 bits` | — |
| 0x08 | Vendor `0xFFA0/0x07` | Input | `7 × 8 bits` | — |

Endpoint associado: `0x83`, interrupt IN, 8 bytes, 4 ms. **Não há endpoint OUT** nesta interface — as escritas de configuração devem usar HID Feature Reports via transferência de controle (`SET_REPORT`), como faz `mouse_m908`.

### Correlação com projetos existentes

- `mouse_m908`: usa `wValue = 0x0302` (Feature/ID 2) com 16 bytes e `0x0303` (Feature/ID 3) com 64 bytes. Isso é consistente com os tamanhos observados aqui (15+1=16, 63+1=64).
- `Dragonize`: descreve "feature report 2 = 16 bytes (8 data), 3 = 64 bytes (56 data)" para o M801 (`fc58`). A contagem de "data" difere do descriptor deste dispositivo — provável diferença de revisão/modelo. **Ponto a confirmar com leitura real.**

## Como reproduzir (somente leitura)

```bash
for i in 1 2 3; do
  xxd -g1 "/sys/bus/hid/devices/0003:04D9:FC5F.000$i/report_descriptor"
done
```
