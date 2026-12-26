//! Local Authenticode verification for pinned files. Discovery uses the local
//! trust store and performs no online revocation checks or trust prompts.
use std::{ffi::c_void, fmt::Write, os::windows::io::RawHandle};

use windows::{
    Win32::{
        Foundation::{HANDLE, HWND, TRUST_E_NOSIGNATURE},
        Security::{
            Cryptography::{
                CERT_CHAIN_POLICY_MICROSOFT_ROOT, CERT_CHAIN_POLICY_PARA, CERT_CHAIN_POLICY_STATUS,
                CERT_NAME_ATTR_TYPE,
                Catalog::{
                    CATALOG_INFO, CryptCATAdminAcquireContext2,
                    CryptCATAdminCalcHashFromFileHandle2, CryptCATAdminEnumCatalogFromHash,
                    CryptCATAdminReleaseCatalogContext, CryptCATAdminReleaseContext,
                    CryptCATCatalogInfoFromContext,
                },
                CertGetNameStringW, CertVerifyCertificateChainPolicy,
                MICROSOFT_ROOT_CERT_CHAIN_POLICY_DISABLE_FLIGHT_ROOT_FLAG, szOID_COMMON_NAME,
                szOID_ORGANIZATION_NAME,
            },
            WinTrust::{
                WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_CATALOG_INFO, WINTRUST_DATA,
                WINTRUST_DATA_0, WINTRUST_DATA_UNION_CHOICE, WINTRUST_FILE_INFO,
                WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_CATALOG, WTD_CHOICE_FILE, WTD_REVOKE_NONE,
                WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE,
                WTHelperGetProvCertFromChain, WTHelperGetProvSignerFromChain,
                WTHelperProvDataFromStateData, WinVerifyTrust,
            },
        },
    },
    core::{HSTRING, PCSTR, PCWSTR, w},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Signature {
    pub(crate) publisher: String,
    pub(crate) microsoft_windows: bool,
    pub(crate) catalog: bool,
}

struct TrustState(WINTRUST_DATA);

impl TrustState {
    fn call(&mut self) -> i32 {
        let mut policy = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        // The member and all referenced buffers are live until CLOSE returns.
        unsafe {
            WinVerifyTrust(
                HWND::default(),
                &mut policy,
                (&mut self.0 as *mut WINTRUST_DATA).cast(),
            )
        }
    }

    fn signer(&self, catalog: bool) -> Option<Signature> {
        // The provider and its certificate chains belong to this live trust state.
        unsafe {
            let data = WTHelperProvDataFromStateData(self.0.hWVTStateData);
            if data.is_null() {
                return None;
            }
            let signer_ptr = WTHelperGetProvSignerFromChain(data, 0, false, 0);
            if signer_ptr.is_null() {
                return None;
            }
            let certificate = WTHelperGetProvCertFromChain(signer_ptr, 0).as_ref()?;
            let signer = signer_ptr.as_ref()?;
            if signer.dwError != 0 || signer.csCertChain == 0 || signer.pChainContext.is_null() {
                return None;
            }
            if certificate.pCert.is_null() {
                return None;
            }
            let attribute = |oid: PCSTR| {
                let mut text = [0u16; 256];
                let len = CertGetNameStringW(
                    certificate.pCert,
                    CERT_NAME_ATTR_TYPE,
                    0,
                    Some(oid.0.cast::<c_void>()),
                    Some(&mut text),
                ) as usize;
                if !(2..text.len()).contains(&len) {
                    return None;
                }
                String::from_utf16(&text[..len - 1]).ok()
            };
            let publisher = attribute(szOID_COMMON_NAME)?;
            let params = CERT_CHAIN_POLICY_PARA {
                cbSize: size_of::<CERT_CHAIN_POLICY_PARA>() as u32,
                dwFlags: MICROSOFT_ROOT_CERT_CHAIN_POLICY_DISABLE_FLIGHT_ROOT_FLAG,
                ..Default::default()
            };
            let mut status = CERT_CHAIN_POLICY_STATUS {
                cbSize: size_of::<CERT_CHAIN_POLICY_STATUS>() as u32,
                ..Default::default()
            };
            let microsoft_windows = publisher == "Microsoft Windows"
                && attribute(szOID_ORGANIZATION_NAME).as_deref() == Some("Microsoft Corporation")
                && CertVerifyCertificateChainPolicy(
                    CERT_CHAIN_POLICY_MICROSOFT_ROOT,
                    signer.pChainContext,
                    &params,
                    &mut status,
                )
                .as_bool()
                && status.dwError == 0;
            Some(Signature {
                publisher,
                microsoft_windows,
                catalog,
            })
        }
    }
}

impl Drop for TrustState {
    fn drop(&mut self) {
        if !self.0.hWVTStateData.is_invalid() {
            self.0.dwStateAction = WTD_STATEACTION_CLOSE;
            self.call();
        }
    }
}

fn trust_data(choice: WINTRUST_DATA_UNION_CHOICE, member: WINTRUST_DATA_0) -> TrustState {
    TrustState(WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: choice,
        Anonymous: member,
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
        ..Default::default()
    })
}

#[derive(Default)]
struct CatalogContext {
    admin: isize,
    catalog: isize,
}

impl Drop for CatalogContext {
    fn drop(&mut self) {
        // Release the child catalog before its owning context.
        unsafe {
            if self.catalog != 0 {
                let _ = CryptCATAdminReleaseCatalogContext(self.admin, self.catalog, 0);
            }
            if self.admin != 0 {
                let _ = CryptCATAdminReleaseContext(self.admin, 0);
            }
        }
    }
}

fn catalog_signature(path: &HSTRING, file: HANDLE) -> Option<Signature> {
    let mut context = CatalogContext::default();
    let mut digest = [0u8; 32];
    let mut len = digest.len() as u32;
    let mut catalog = CATALOG_INFO {
        cbStruct: size_of::<CATALOG_INFO>() as u32,
        ..Default::default()
    };
    // Query only the registered SHA-256 catalog for this specific pinned handle.
    unsafe {
        CryptCATAdminAcquireContext2(&mut context.admin, None, w!("SHA256"), None, None).ok()?;
        CryptCATAdminCalcHashFromFileHandle2(
            context.admin,
            file,
            &mut len,
            Some(digest.as_mut_ptr()),
            None,
        )
        .ok()?;
        if len != digest.len() as u32 {
            return None;
        }
        context.catalog = CryptCATAdminEnumCatalogFromHash(context.admin, &digest, None, None);
        if context.catalog == 0 {
            return None;
        }
        CryptCATCatalogInfoFromContext(context.catalog, &mut catalog, 0).ok()?;
    }
    let mut member = String::with_capacity(64);
    for byte in digest {
        write!(member, "{byte:02X}").ok()?;
    }
    let member = HSTRING::from(member);
    let mut info = WINTRUST_CATALOG_INFO {
        cbStruct: size_of::<WINTRUST_CATALOG_INFO>() as u32,
        pcwszCatalogFilePath: PCWSTR(catalog.wszCatalogFile.as_ptr()),
        pcwszMemberTag: PCWSTR(member.as_ptr()),
        pcwszMemberFilePath: PCWSTR(path.as_ptr()),
        hMemberFile: file,
        pbCalculatedFileHash: digest.as_mut_ptr(),
        cbCalculatedFileHash: len,
        hCatAdmin: context.admin,
        ..Default::default()
    };
    let mut state = trust_data(
        WTD_CHOICE_CATALOG,
        WINTRUST_DATA_0 {
            pCatalog: &mut info,
        },
    );
    (state.call() == 0).then(|| state.signer(true)).flatten()
}

pub(crate) fn verify(path: &HSTRING, file: RawHandle) -> Option<Signature> {
    let file = HANDLE(file);
    let mut info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(path.as_ptr()),
        hFile: file,
        ..Default::default()
    };
    let mut state = trust_data(WTD_CHOICE_FILE, WINTRUST_DATA_0 { pFile: &mut info });
    match state.call() {
        0 => state.signer(false),
        error if error == TRUST_E_NOSIGNATURE.0 => {
            drop(state);
            catalog_signature(path, file)
        }
        _ => None,
    }
}
