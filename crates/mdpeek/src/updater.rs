#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod platform {
    use std::{
        ffi::OsString,
        fs::{File, OpenOptions},
        io::Read as _,
        os::windows::{
            ffi::{OsStrExt as _, OsStringExt as _},
            fs::OpenOptionsExt as _,
        },
        path::PathBuf,
        ptr::{null, null_mut},
        sync::OnceLock,
        time::Duration,
    };

    use anyhow::{Context as _, Result, ensure};
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    use minisign_verify::{PublicKey, Signature};
    use semver::Version;
    use serde::Deserialize;
    use sha2::{Digest, Sha256};
    use tempfile::TempDir;
    use windows_sys::{
        Win32::{
            Storage::FileSystem::FILE_SHARE_READ,
            System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
            UI::{
                Shell::{SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW},
                WindowsAndMessaging::SW_SHOWNORMAL,
            },
        },
        w,
    };

    const RELEASES: &str = "https://github.com/sanketpatel32/Mdpeek/releases";
    const MAX_INSTALLER_BYTES: u64 = 64 * 1024 * 1024;
    // Public key used by the v2 updater and still used by the release signer.
    const RELEASE_KEY: &str = "RWQRHtCc4VtWTanqx+gy+fbKMMkiA8CLRmq6ECotUbMneOozGgwPyWPs";

    #[derive(Deserialize)]
    struct Manifest {
        version: String,
        platforms: Platforms,
    }

    #[derive(Deserialize)]
    struct Platforms {
        #[serde(rename = "windows-x86_64")]
        windows: Installer,
    }

    #[derive(Deserialize)]
    struct Installer {
        url: String,
        signature: String,
        #[serde(default)]
        blocks: Vec<String>,
        #[serde(default, rename = "deltaBase")]
        delta_base: String,
    }

    pub struct PreparedUpdate {
        pub version: String,
        installer: PathBuf,
        // Deny writes and deletion until Windows has opened the verified image.
        _locked: File,
        directory: TempDir,
    }

    impl PreparedUpdate {
        pub fn launch(&mut self) -> Result<()> {
            let path = self
                .installer
                .as_os_str()
                .encode_wide()
                .chain([0])
                .collect::<Vec<_>>();
            let directory = self
                .directory
                .path()
                .as_os_str()
                .encode_wide()
                .chain([0])
                .collect::<Vec<_>>();
            let mut execute = SHELLEXECUTEINFOW {
                cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
                fMask: SEE_MASK_NOASYNC,
                lpVerb: w!("runas"),
                lpFile: path.as_ptr(),
                lpParameters: w!("/P /UPDATE /R"),
                lpDirectory: directory.as_ptr(),
                nShow: SW_SHOWNORMAL,
                ..Default::default()
            };
            // GPUI initializes OLE on the UI thread. All string buffers outlive this call.
            if unsafe { ShellExecuteExW(&mut execute) } == 0 {
                return Err(std::io::Error::last_os_error())
                    .context("could not launch the installer");
            }
            // NSIS reads its image after launch. Leave successful launches in the OS temp folder.
            self.directory.disable_cleanup(true);
            Ok(())
        }
    }

    fn registered_install() -> Option<PathBuf> {
        let mut path = [0u16; 32_768];
        let mut size = std::mem::size_of_val(&path) as u32;
        // Read the default string in the NSIS machine-wide install key.
        let status = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                w!(r"Software\mdpeek\mdpeek"),
                null(),
                RRF_RT_REG_SZ,
                null_mut(),
                path.as_mut_ptr().cast(),
                &mut size,
            )
        };
        let end = path.iter().position(|&unit| unit == 0)?;
        if status != 0 || end == 0 {
            return None;
        }
        let path = PathBuf::from(OsString::from_wide(&path[..end]));
        path.is_absolute().then_some(path)
    }

    pub fn supported() -> bool {
        static SUPPORTED: OnceLock<bool> = OnceLock::new();
        *SUPPORTED.get_or_init(|| {
            registered_install().is_some_and(|location| {
                location.join("uninstall.exe").is_file()
                    && std::env::current_exe().is_ok_and(|current| {
                        same_file::is_same_file(current, location.join("mdpeek.exe"))
                            .unwrap_or(false)
                    })
            })
        })
    }

    fn fetch(agent: &ureq::Agent, url: &str, limit: u64) -> Result<Vec<u8>> {
        let bytes = agent
            .get(url)
            .call()?
            .body_mut()
            .with_config()
            .limit(limit)
            .read_to_vec()?;
        Ok(bytes)
    }

    const BLOCK: usize = 4096;
    const CACHE_LIMIT: usize = 64 * BLOCK;

    // Fetch at most two ranges around the longest unchanged run. The final
    // signature verification is authoritative, even when the cache matches.
    fn reusable(bytes: &[u8], hashes: &[String]) -> Option<std::ops::Range<usize>> {
        let mut start = 0;
        let mut longest = 0..0;
        for (index, (block, expected)) in bytes
            .as_chunks::<BLOCK>()
            .0
            .iter()
            .zip(hashes)
            .take(64)
            .enumerate()
        {
            if STANDARD.encode(Sha256::digest(block)) != *expected {
                start = index + 1;
            } else if index + 1 - start > longest.len() {
                longest = start..index + 1;
            }
        }
        (longest.len() >= 8).then_some(longest.start * BLOCK..longest.end * BLOCK)
    }

    fn reconstruct(base: &[u8], patch: &[u8]) -> Result<Vec<u8>> {
        ensure!(
            patch.starts_with(b"MDP1") && patch.len() >= 36,
            "Invalid patch"
        );
        ensure!(patch[4..36] == Sha256::digest(base)[..], "Different base");
        let mut input = &patch[36..];
        let mut output = Vec::new();
        while !input.is_empty() {
            ensure!(input.len() >= 8, "Truncated operation");
            let offset = u32::from_le_bytes(input[..4].try_into()?);
            let count = u32::from_le_bytes(input[4..8].try_into()?) as usize;
            input = &input[8..];
            ensure!(
                count > 0 && count <= MAX_INSTALLER_BYTES as usize - output.len(),
                "Invalid length"
            );
            if offset == u32::MAX {
                let (literal, rest) = input.split_at_checked(count).context("Missing literal")?;
                output.extend_from_slice(literal);
                input = rest;
            } else {
                let from = offset as usize;
                output.extend_from_slice(base.get(from..from + count).context("Outside base")?);
            }
        }
        Ok(output)
    }

    fn differential(agent: &ureq::Agent, release: &Installer) -> Result<Vec<u8>> {
        ensure!(!release.delta_base.is_empty(), "No patch");
        let mut base = Vec::new();
        File::open(
            registered_install()
                .context("No base")?
                .join("update-base.bin"),
        )?
        .take(MAX_INSTALLER_BYTES)
        .read_to_end(&mut base)?;
        ensure!(
            STANDARD.encode(Sha256::digest(&base)) == release.delta_base,
            "Different base"
        );
        let patch = fetch(
            agent,
            &format!("{}.delta", release.url),
            MAX_INSTALLER_BYTES,
        )?;
        reconstruct(&base, &patch)
    }

    fn partial(
        agent: &ureq::Agent,
        release: &Installer,
        cache: &std::path::Path,
    ) -> Result<Vec<u8>> {
        let mut cached = Vec::new();
        File::open(cache)?
            .take(CACHE_LIMIT as u64)
            .read_to_end(&mut cached)?;
        let range = reusable(&cached, &release.blocks).context("No reusable blocks")?;
        let request = |spec: String, limit: u64| -> Result<Vec<u8>> {
            let mut response = agent.get(&release.url).header("Range", spec).call()?;
            ensure!(response.status().as_u16() == 206, "Server ignored range");
            Ok(response
                .body_mut()
                .with_config()
                .limit(limit)
                .read_to_vec()?)
        };
        let mut bytes = if range.start == 0 {
            Vec::new()
        } else {
            request(format!("bytes=0-{}", range.start - 1), range.start as u64)?
        };
        ensure!(bytes.len() == range.start, "Incomplete prefix");
        bytes.extend_from_slice(&cached[range.clone()]);
        bytes.extend(request(
            format!("bytes={}-", range.end),
            MAX_INSTALLER_BYTES - range.end as u64,
        )?);
        Ok(bytes)
    }

    fn release_filename(version: &Version, url: &str) -> Result<String> {
        let filename = format!("mdpeek-{version}-setup.exe");
        ensure!(
            url == format!("{RELEASES}/download/v{version}/{filename}"),
            "unexpected installer URL"
        );
        Ok(filename)
    }

    fn matches_signed_release(comment: &str, version: &Version, filename: &str) -> bool {
        let version = format!("version:{version}");
        let filename = format!("file:{filename}");
        let mut fields = comment.split('\t');
        fields
            .next()
            .is_some_and(|field| field.starts_with("timestamp:"))
            && fields.next() == Some(filename.as_str())
            && fields.next() == Some(version.as_str())
            && fields.next().is_none()
    }

    fn cleanup_staged(temp: &std::path::Path) {
        use std::os::windows::fs::MetadataExt;
        let Ok(entries) = std::fs::read_dir(temp) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(suffix) = name.to_str().and_then(|s| s.strip_prefix("mdpeek-update-")) else {
                continue;
            };
            if suffix.len() != 6 || !suffix.bytes().all(|c| c.is_ascii_alphanumeric()) {
                continue;
            }
            let dir = entry.path();
            let Ok(meta) = dir.symlink_metadata() else {
                continue;
            };
            if !meta.is_dir()
                || meta.file_attributes() & 0x400 != 0
                || meta
                    .modified()
                    .ok()
                    .and_then(|time| time.elapsed().ok())
                    .is_none_or(|age| age.as_secs() <= 7 * 86400)
            {
                continue;
            }
            let Ok(children) = std::fs::read_dir(&dir) else {
                continue;
            };
            let children = children.collect::<std::io::Result<Vec<_>>>();
            let Ok(children) = children else { continue };
            let [installer] = children.as_slice() else {
                continue;
            };
            let file = installer.file_name();
            if file
                .to_str()
                .and_then(|n| n.strip_prefix("mdpeek-"))
                .and_then(|n| n.strip_suffix("-setup.exe"))
                .is_some_and(|v| Version::parse(v).is_ok())
                && installer.file_type().is_ok_and(|kind| kind.is_file())
                && std::fs::remove_file(installer.path()).is_ok()
            {
                let _ = std::fs::remove_dir(dir);
            }
        }
    }

    pub fn prepare() -> Result<Option<PreparedUpdate>> {
        ensure!(supported(), "updates require the Windows installer");
        let local_app_data =
            std::env::var_os("LOCALAPPDATA").context("local user data directory is unavailable")?;
        let temp = PathBuf::from(local_app_data).join("Temp");
        cleanup_staged(&temp);
        let agent = ureq::Agent::config_builder()
            .https_only(true)
            .max_redirects(5)
            .timeout_global(Some(Duration::from_secs(90)))
            .build()
            .new_agent();
        let manifest = fetch(
            &agent,
            &format!("{RELEASES}/latest/download/latest.json"),
            64 * 1024,
        )
        .context("could not download the update manifest")?;
        let manifest: Manifest =
            serde_json::from_slice(&manifest).context("invalid update manifest")?;
        let version = Version::parse(&manifest.version).context("invalid update version")?;
        let current = Version::parse(env!("CARGO_PKG_VERSION"))?;
        if version <= current || !version.pre.is_empty() || !version.build.is_empty() {
            return Ok(None);
        }

        let release = manifest.platforms.windows;
        let filename = release_filename(&version, &release.url)?;
        let public_key = PublicKey::from_base64(RELEASE_KEY)?;
        let signature =
            Signature::decode(&String::from_utf8(STANDARD.decode(&release.signature)?)?)?;
        ensure!(
            matches_signed_release(signature.trusted_comment(), &version, &filename),
            "installer signature has the wrong release version"
        );
        let cache = crate::settings::config_dir().join("updater-blocks.bin");
        let mut bytes = match differential(&agent, &release)
            .or_else(|_| partial(&agent, &release, &cache))
        {
            Ok(candidate) if public_key.verify(&candidate, &signature, false).is_ok() => candidate,
            _ => fetch(&agent, &release.url, MAX_INSTALLER_BYTES)
                .context("could not download the installer")?,
        };
        public_key
            .verify(&bytes, &signature, false)
            .context("installer signature verification failed")?;

        let directory = tempfile::Builder::new()
            .prefix("mdpeek-update-")
            .tempdir_in(temp)?;
        let installer = directory.path().join(filename);
        // Create a new file and pin it with a read lock through elevation. Check the on-disk bytes
        // through that handle so even the transition from writing to pinning cannot swap the image.
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&installer)?;
        std::io::Write::write_all(&mut output, &bytes)?;
        drop(output);
        let mut locked = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&installer)?;
        bytes.clear();
        (&mut locked)
            .take(MAX_INSTALLER_BYTES + 1)
            .read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() as u64 <= MAX_INSTALLER_BYTES,
            "staged installer is too large"
        );
        public_key
            .verify(&bytes, &signature, false)
            .context("staged installer signature verification failed")?;

        if !cache.is_symlink() {
            let _ = crate::workspace::write_file_atomically(
                &cache,
                &bytes[..bytes.len().min(CACHE_LIMIT)],
            );
        }
        Ok(Some(PreparedUpdate {
            version: version.to_string(),
            installer,
            _locked: locked,
            directory,
        }))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn delta_roundtrip_and_invalid_ranges() {
            let base = vec![42; 40000];
            let mut patch = b"MDP1".to_vec();
            patch.extend(Sha256::digest(&base));
            patch.extend([255, 255, 255, 255, 1, 0, 0, 0, 13, 10, 0, 0, 0, 2, 0, 0, 0]);
            assert_eq!(reconstruct(&base, &patch).unwrap(), [13, 42, 42]);
            assert!(reconstruct(b"wrong", &patch).is_err());
            patch[45..49].copy_from_slice(&50000u32.to_le_bytes());
            assert!(reconstruct(&base, &patch).is_err());
            assert!(reconstruct(&base, &patch[..40]).is_err());
        }

        #[test]
        fn reusable_ranges_are_bounded_and_skip_changed_blocks() {
            let mut bytes = vec![1; CACHE_LIMIT + BLOCK];
            let hashes = bytes
                .chunks_exact(BLOCK)
                .map(|chunk| STANDARD.encode(Sha256::digest(chunk)))
                .collect::<Vec<_>>();
            bytes[BLOCK] = 0;
            assert_eq!(reusable(&bytes, &hashes), Some(2 * BLOCK..CACHE_LIMIT));
            assert_eq!(reusable(&bytes, &hashes[..7]), None);
            assert_eq!(reusable(&bytes, &[]), None);
        }

        #[test]
        fn installer_url_and_signed_fields_bind_the_release() {
            let version = Version::new(3, 4, 1);
            let url = format!("{RELEASES}/download/v3.4.1/mdpeek-3.4.1-setup.exe");
            let filename = release_filename(&version, &url).unwrap();
            assert!(
                release_filename(&version, &url.replace("github.com", "mirror.example")).is_err()
            );
            assert!(matches_signed_release(
                "timestamp:1796224807\tfile:mdpeek-3.4.1-setup.exe\tversion:3.4.1",
                &version,
                &filename
            ));
            assert!(!matches_signed_release(
                "timestamp:1796224807\tfile:mdpeek-3.4.1-setup.exe\tversion:3.4.0",
                &version,
                &filename
            ));
        }
    }
}

#[cfg(not(all(target_os = "windows", target_arch = "x86_64")))]
mod platform {
    pub struct PreparedUpdate {
        pub version: String,
    }

    impl PreparedUpdate {
        pub fn launch(&mut self) -> anyhow::Result<()> {
            anyhow::bail!("updates require the Windows installer")
        }
    }

    pub fn prepare() -> anyhow::Result<Option<PreparedUpdate>> {
        Ok(None)
    }

    pub fn supported() -> bool {
        false
    }
}

pub use platform::{PreparedUpdate, prepare, supported};
