use windows::Win32::System::{
    Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize},
    WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize},
};

pub(crate) struct Apartment;

impl Apartment {
    pub(crate) fn enter() -> windows::core::Result<Self> {
        // The guard stays on the worker which initialized COM.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
        Ok(Self)
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

pub(crate) struct WinRtApartment;

impl WinRtApartment {
    pub(crate) fn enter() -> windows::core::Result<Self> {
        // The guard stays on the blocking worker which initialized WinRT.
        unsafe { RoInitialize(RO_INIT_MULTITHREADED) }?;
        Ok(Self)
    }
}

impl Drop for WinRtApartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() };
    }
}
