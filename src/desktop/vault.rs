use std::{
    fs,
    io::Write,
    path::Path,
    ptr::{null, null_mut},
    sync::atomic::{AtomicU64, Ordering},
};
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    },
};

const VAULT_MAGIC: &[u8] = b"QKDPAPI1\0";
static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

pub fn is_encrypted_bytes(raw: &[u8]) -> bool {
    raw.starts_with(VAULT_MAGIC)
}

fn protect(plain: &[u8]) -> Result<Vec<u8>, String> {
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: u32::try_from(plain.len()).map_err(|_| "Data too large".to_owned())?,
            pbData: plain.as_ptr().cast_mut(),
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        let ok = CryptProtectData(
            &input,
            null(),
            null(),
            null(),
            null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        );
        if ok == 0 || output.pbData.is_null() {
            return Err(crate::lang::tr("本机加密失败，请检查系统安全服务状态。").to_owned());
        }
        let slice = std::slice::from_raw_parts(output.pbData, output.cbData as usize);
        let mut out = Vec::with_capacity(VAULT_MAGIC.len() + slice.len());
        out.extend_from_slice(VAULT_MAGIC);
        out.extend_from_slice(slice);
        LocalFree(output.pbData.cast());
        Ok(out)
    }
}

fn unprotect(cipher: &[u8]) -> Result<Vec<u8>, String> {
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: u32::try_from(cipher.len()).map_err(|_| "Data too large".to_owned())?,
            pbData: cipher.as_ptr().cast_mut(),
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        let ok = CryptUnprotectData(
            &input,
            null_mut(),
            null(),
            null(),
            null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        );
        if ok == 0 || output.pbData.is_null() {
            return Err(
                crate::lang::tr("无法解密短语库：该文件由其他 Windows 账户加密或已损坏。")
                    .to_owned(),
            );
        }
        let plain = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        LocalFree(output.pbData.cast());
        Ok(plain)
    }
}

pub fn read_text(path: &Path) -> Result<(String, bool), String> {
    let raw = fs::read(path).map_err(|e| e.to_string())?;
    if is_encrypted_bytes(&raw) {
        let plain = unprotect(&raw[VAULT_MAGIC.len()..])?;
        let text = String::from_utf8(plain)
            .map_err(|_| crate::lang::tr("解密后的短语库编码无效。").to_owned())?;
        Ok((text, true))
    } else {
        let text = String::from_utf8(raw)
            .map_err(|_| crate::lang::tr("短语库文件不是有效的 UTF-8 编码。").to_owned())?;
        Ok((text, false))
    }
}

pub fn write_atomic(path: &Path, text: &str, encrypt: bool) -> Result<(), String> {
    let bytes = if encrypt {
        protect(text.as_bytes())?
    } else {
        text.as_bytes().to_vec()
    };
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("{}.{seq}.tmp", std::process::id()));
    let write_res = (|| -> std::io::Result<()> {
        let mut f = fs::File::create_new(&tmp)?;
        f.write_all(&bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, path)
    })();
    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    Ok(())
}

pub fn write_backup(path: &Path, text: &str, encrypt: bool) -> Result<(), String> {
    let bytes = if encrypt {
        protect(text.as_bytes())?
    } else {
        text.as_bytes().to_vec()
    };
    fs::write(path, bytes).map_err(|e| e.to_string())
}
