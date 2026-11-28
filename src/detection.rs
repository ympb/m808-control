//! Detecção do M808 e da interface de configuração via sysfs.

use std::fs;

use crate::error::M808Error;
use crate::protocol::{PID, VID};

#[derive(Clone, Debug, PartialEq)]
pub struct DetectedDevice {
    pub hid_id: String,
    pub hidraw: String,
    pub driver: String,
    pub descriptor_len: usize,
    pub is_config_interface: bool,
}

fn read_trim(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_default().trim().to_string()
}

pub fn has_vendor_page(desc: &[u8]) -> bool {
    desc.windows(3).any(|w| w == [0x06, 0xa0, 0xff])
}

/// Feature reports declarados no descritor: (ID, bytes de payload).
pub fn feature_reports(desc: &[u8]) -> Vec<(u8, usize)> {
    let mut out = Vec::new();
    let (mut i, mut report_size, mut report_count, mut report_id) = (0usize, 0usize, 0usize, 0u8);
    while i < desc.len() {
        let b = desc[i];
        i += 1;
        if b == 0xfe {
            let n = *desc.get(i).unwrap_or(&0) as usize;
            i += 2 + n;
            continue;
        }
        let raw = (b & 0x03) as usize;
        let size = if raw == 3 { 4 } else { raw };
        let typ = (b >> 2) & 0x03;
        let tag = b >> 4;
        let mut value = 0u32;
        for k in 0..size {
            value |= (*desc.get(i + k).unwrap_or(&0) as u32) << (8 * k);
        }
        i += size;
        if typ == 1 {
            match tag {
                7 => report_size = value as usize,
                9 => report_count = value as usize,
                8 => report_id = value as u8,
                _ => {}
            }
        }
        if typ == 0 && tag == 0x0b && report_id != 0 && report_size > 0 && report_count > 0 {
            let bytes = (report_size * report_count + 7) / 8;
            if !out.iter().any(|(id, _)| *id == report_id) {
                out.push((report_id, bytes));
            }
        }
    }
    out
}

pub fn scan() -> Result<Vec<DetectedDevice>, M808Error> {
    let mut out = Vec::new();
    let rd = fs::read_dir("/sys/bus/hid/devices")
        .map_err(|_| M808Error::NotFound)?;
    for entry in rd.flatten() {
        let hid_id = entry.file_name().to_string_lossy().into_owned();
        let base = format!("/sys/bus/hid/devices/{}", hid_id);
        if !hid_id.starts_with("0003:") {
            continue;
        }
        let vid = read_trim(&format!("{}/id/vendor", base)).to_lowercase();
        let pid = read_trim(&format!("{}/id/product", base)).to_lowercase();
        if vid != format!("{:04x}", VID) || pid != format!("{:04x}", PID) {
            continue;
        }
        let hidraw = fs::read_dir(format!("{}/hidraw", base))
            .ok()
            .and_then(|mut it| it.next())
            .and_then(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .unwrap_or_default();
        let driver = fs::read_link(format!("{}/driver", base))
            .ok()
            .and_then(|p| p.file_name().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_default();
        let desc = fs::read(format!("{}/report_descriptor", base)).unwrap_or_default();
        out.push(DetectedDevice {
            hid_id,
            hidraw,
            driver,
            descriptor_len: desc.len(),
            is_config_interface: has_vendor_page(&desc),
        });
    }
    out.sort_by(|a, b| a.hid_id.cmp(&b.hid_id));
    if out.is_empty() {
        Err(M808Error::NotFound)
    } else {
        Ok(out)
    }
}

/// Diretório sysfs do dispositivo USB do mouse (para USBDEVFS_RESET).
pub fn usb_device_sysfs() -> Option<String> {
    let rd = fs::read_dir("/sys/bus/usb/devices").ok()?;
    for e in rd.flatten() {
        let p = e.path();
        let v = read_trim(&format!("{}/idVendor", p.display())).to_lowercase();
        let d = read_trim(&format!("{}/idProduct", p.display())).to_lowercase();
        if v == format!("{:04x}", VID) && d == format!("{:04x}", PID) {
            return Some(p.to_string_lossy().into_owned());
        }
    }
    None
}

/// Caminho do nó usbfs (`/dev/bus/usb/BBB/DDD`) do mouse conectado.
pub fn usbfs_node() -> Option<String> {
    let sys = usb_device_sysfs()?;
    let bus = read_trim(&format!("{}/busnum", sys));
    let dev = read_trim(&format!("{}/devnum", sys));
    if bus.is_empty() || dev.is_empty() {
        return None;
    }
    Some(format!("/dev/bus/usb/{:0>3}/{:0>3}", bus, dev))
}

pub fn config_interface(devices: &[DetectedDevice]) -> Option<&DetectedDevice> {
    devices.iter().find(|d| d.is_config_interface && !d.hidraw.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DESC_IF2: &[u8] = &[
        0x06, 0xa0, 0xff, 0x09, 0x01, 0xa1, 0x01, 0x85, 0x02, 0x09, 0x02, 0x15, 0x00,
        0x26, 0xff, 0x00, 0x75, 0x08, 0x95, 0x0f, 0xb1, 0x02, 0x85, 0x03, 0x09, 0x03,
        0x95, 0x3f, 0xb1, 0x02, 0x85, 0x04, 0x09, 0x04, 0x95, 0xff, 0xb1, 0x02, 0xc0,
    ];

    #[test]
    fn detecta_pagina_vendor() {
        assert!(has_vendor_page(DESC_IF2));
        assert!(!has_vendor_page(&[0x05, 0x01, 0x09, 0x02, 0xa1, 0x01]));
    }

    #[test]
    fn decodifica_feature_reports() {
        assert_eq!(
            feature_reports(DESC_IF2),
            vec![(0x02, 15), (0x03, 63), (0x04, 255)]
        );
    }
}
