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
const MAX_LIBRARY_BYTES: u64 = 16 * 1024 * 1024;
static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

pub fn is_encrypted_bytes(raw: &[u8]) -> bool {
    raw.starts_with(VAULT_MAGIC)
}

unsafe fn zeroize_raw(ptr: *mut u8, len: usize) {
    for i in 0..len {
        unsafe {
            std::ptr::write_volatile(ptr.add(i), 0);
        }
    }
    std::sync::atomic::compiler_fence(Ordering::SeqCst);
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
        let len = output.cbData as usize;
        let plain = std::slice::from_raw_parts(output.pbData, len).to_vec();
        zeroize_raw(output.pbData, len);
        LocalFree(output.pbData.cast());
        Ok(plain)
    }
}

pub fn read_text(path: &Path) -> Result<(String, bool), String> {
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    if meta.len() > MAX_LIBRARY_BYTES {
        return Err(crate::lang::tr("短语库文件过大，已取消读取。").to_owned());
    }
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
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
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
        for attempt in 0..3 {
            match fs::rename(&tmp, path) {
                Ok(()) => return Ok(()),
                Err(e) if attempt == 2 => return Err(e),
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(25)),
            }
        }
        Ok(())
    })();
    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    Ok(())
}

pub fn write_backup(path: &Path, text: &str, encrypt: bool) -> Result<(), String> {
    write_atomic(path, text, encrypt)
}

pub fn sync_backup_encryption(path: &Path, encrypt: bool) {
    if !path.is_file() {
        return;
    }
    if let Ok((text, was_enc)) = read_text(path)
        && was_enc != encrypt
    {
        let _ = write_atomic(path, &text, encrypt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_atomic_creates_missing_parent_dirs() {
        let root = std::env::temp_dir().join(format!(
            "quickkeys_vault_test_{}",
            std::process::id()
        ));
        let nested = root.join("Data").join("Backups").join("previous.qkeys");
        let _ = fs::remove_dir_all(&root);
        write_atomic(&nested, "hello", false).unwrap();
        let (content, enc) = read_text(&nested).unwrap();
        assert_eq!(content, "hello");
        assert!(!enc);
        let _ = fs::remove_dir_all(&root);
    }
}
