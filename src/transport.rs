//! Transporte HID. O padrão `Transport` permite mock nos testes.

use std::ffi::CString;
use std::os::fd::RawFd;
use std::os::raw::{c_char, c_int, c_ulong, c_void};

use crate::error::M808Error;

const O_RDWR: c_int = 0x2;

extern "C" {
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
}

/// Abstração mínima: SET_REPORT / GET_REPORT de feature reports.
pub trait Transport {
    fn set_feature(&mut self, data: &[u8], size: usize) -> Result<(), M808Error>;
    fn get_feature(&mut self, report_id: u8, size: usize) -> Result<Vec<u8>, M808Error>;
}

fn ioctl_request(direction: u64, nr: u64, size: usize) -> c_ulong {
    (direction << 30 | (size as u64) << 16 | (b'H' as u64) << 8 | nr) as c_ulong
}

/// Permite usar `&mut T` como transporte (ex.: fila emprestada pelo gerenciador).
impl<T: Transport + ?Sized> Transport for &mut T {
    fn set_feature(&mut self, data: &[u8], size: usize) -> Result<(), M808Error> {
        (**self).set_feature(data, size)
    }

    fn get_feature(&mut self, report_id: u8, size: usize) -> Result<Vec<u8>, M808Error> {
        (**self).get_feature(report_id, size)
    }
}

/// Reenumera o mouse via USBDEVFS_RESET no nó usbfs (sem root quando a regra
/// udev cobre também o subsistema `usb`). É o que faz o firmware recarregar
/// DPI/polling imediatamente após a escrita.
pub fn usb_reset(usbfs_path: &str) -> Result<(), M808Error> {
    const USBDEVFS_RESET: c_ulong = 0x5514;
    let c = CString::new(usbfs_path)
        .map_err(|_| M808Error::Communication("caminho usbfs inválido".into()))?;
    let fd = unsafe { open(c.as_ptr(), O_RDWR) };
    if fd < 0 {
        return Err(M808Error::from_io(&std::io::Error::last_os_error()));
    }
    let r = unsafe { ioctl(fd, USBDEVFS_RESET) };
    let err = if r < 0 {
        Some(std::io::Error::last_os_error())
    } else {
        None
    };
    unsafe { close(fd) };
    match err {
        Some(e) => Err(M808Error::from_io(&e)),
        None => Ok(()),
    }
}

pub struct HidrawTransport {
    fd: RawFd,
    pub path: String,
}

impl HidrawTransport {
    pub fn open(path: &str) -> Result<Self, M808Error> {
        let c = CString::new(path).map_err(|_| M808Error::Communication("caminho inválido".into()))?;
        let fd = unsafe { open(c.as_ptr(), O_RDWR) };
        if fd < 0 {
            return Err(M808Error::from_io(&std::io::Error::last_os_error()));
        }
        Ok(Self {
            fd,
            path: path.to_string(),
        })
    }
}

impl Transport for HidrawTransport {
    fn set_feature(&mut self, data: &[u8], size: usize) -> Result<(), M808Error> {
        if data.len() > size || size > 64 {
            return Err(M808Error::Validation("pacote feature inválido".into()));
        }
        let mut buf = vec![0u8; size];
        buf[..data.len()].copy_from_slice(data);
        let request = ioctl_request(0x3, 0x06, size); // WRITE|READ
        let r = unsafe { ioctl(self.fd, request, buf.as_mut_ptr() as *mut c_void) };
        if r < 0 {
            return Err(M808Error::from_io(&std::io::Error::last_os_error()));
        }
        Ok(())
    }

    fn get_feature(&mut self, report_id: u8, size: usize) -> Result<Vec<u8>, M808Error> {
        let mut buf = vec![0u8; size];
        buf[0] = report_id;
        let request = ioctl_request(0x3, 0x07, size); // WRITE|READ
        let r = unsafe { ioctl(self.fd, request, buf.as_mut_ptr() as *mut c_void) };
        if r < 0 {
            return Err(M808Error::from_io(&std::io::Error::last_os_error()));
        }
        Ok(buf)
    }
}

impl Drop for HidrawTransport {
    fn drop(&mut self) {
        if self.fd >= 0 {
            unsafe { close(self.fd) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_hidraw_tem_formato_correto() {
        // HIDIOCSFEATURE(16) = 0xc0104806 (constantes conferidas com /usr/include/linux/hidraw.h)
        assert_eq!(ioctl_request(0x3, 0x06, 16), 0xc0104806);
        assert_eq!(ioctl_request(0x3, 0x07, 64), 0xc0404807);
    }
}
