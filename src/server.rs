use std::fs;

use zed_extension_api::{self as zed, make_file_executable, Result};

/// JetBrains 공식 Kotlin LSP(`kotlin-lsp`)를 내려받아 실행 바이너리 경로를 제공한다.
///
/// 배포는 JetBrains CDN의 standalone 아카이브를 쓴다. 버전은 kotlin-lsp 저장소의
/// `RELEASES.md` 최상단 `### v<version>` 항목에서 읽는다.
pub struct KotlinLsp {
    cached_binary_path: Option<String>,
}

impl KotlinLsp {
    pub const LANGUAGE_SERVER_ID: &'static str = "kotlin-lsp";

    pub fn new() -> Self {
        Self {
            cached_binary_path: None,
        }
    }

    /// 필요하면 서버를 내려받고, 실행할 `bin/intellij-server` 경로를 돌려준다.
    pub fn language_server_binary_path(
        &mut self,
        language_server_id: &zed::LanguageServerId,
    ) -> Result<String> {
        if let Some(path) = self.cached_binary_path.as_ref() {
            return Ok(path.clone());
        }

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );
        let version = get_version()?;

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::Downloading,
        );

        let binary_path = download_from_jetbrains(version)?;

        self.cached_binary_path = Some(binary_path.clone());
        Ok(binary_path)
    }
}

fn extract_version_from_markdown(contents: &str) -> Option<String> {
    contents
        .lines()
        .find_map(|line| line.strip_prefix("### v"))
        .map(|version| version.to_string())
}

/// `RELEASES.md`에서 최신 버전 문자열(예: `262.7569.0`)을 읽는다.
fn get_version() -> Result<String> {
    let url = "https://raw.githubusercontent.com/Kotlin/kotlin-lsp/refs/heads/main/RELEASES.md"
        .to_string();
    let result = zed::http_client::fetch(&zed::http_client::HttpRequest {
        method: zed::http_client::HttpMethod::Get,
        url,
        headers: vec![],
        body: None,
        redirect_policy: zed::http_client::RedirectPolicy::NoFollow,
    })?;
    let body =
        String::from_utf8(result.body).map_err(|_| "Failed to fetch RELEASES.md".to_owned())?;
    extract_version_from_markdown(&body)
        .ok_or_else(|| "Failed to extract version from RELEASES.md".into())
}

/// 플랫폼별 standalone 아카이브를 내려받아 풀고, `bin/intellij-server` 경로를 돌려준다.
fn download_from_jetbrains(version: String) -> Result<String> {
    let (os, arch) = zed::current_platform();

    // 참고 URL 패턴 (RELEASES.md의 "Standalone Kotlin LSP Archive"):
    //   LINUX      https://download-cdn.jetbrains.com/kotlin-lsp/<v>/kotlin-server-<v>.tar.gz
    //   LINUX ARM  https://download-cdn.jetbrains.com/kotlin-lsp/<v>/kotlin-server-<v>-aarch64.tar.gz
    //   MAC        https://download-cdn.jetbrains.com/kotlin-lsp/<v>/kotlin-server-<v>.sit
    //   MAC ARM    https://download-cdn.jetbrains.com/kotlin-lsp/<v>/kotlin-server-<v>-aarch64.sit
    //   WIN        https://download-cdn.jetbrains.com/kotlin-lsp/<v>/kotlin-server-<v>.win.zip
    //   WIN ARM    https://download-cdn.jetbrains.com/kotlin-lsp/<v>/kotlin-server-<v>-aarch64.win.zip

    let arch_suffix = match arch {
        zed::Architecture::X8664 => "",
        zed::Architecture::Aarch64 => "-aarch64",
        _ => return Err("Kotlin LSP does not support the x86 architecture.".to_string()),
    };

    let asset_name = match os {
        zed::Os::Windows => format!("kotlin-server-{version}{arch_suffix}.win.zip"),
        zed::Os::Mac => format!("kotlin-server-{version}{arch_suffix}.sit"),
        zed::Os::Linux => format!("kotlin-server-{version}{arch_suffix}.tar.gz"),
    };

    let url = format!("https://download-cdn.jetbrains.com/kotlin-lsp/{version}/{asset_name}");

    let extension_dir = format!(
        "{server_id}-{version}",
        server_id = KotlinLsp::LANGUAGE_SERVER_ID
    );

    // Windows zip은 최상위에 곧바로 `bin/`을 담지만, tar.gz / sit는 `kotlin-server-<v>/`
    // 하위 디렉토리로 감싼다.
    let target_dir = match os {
        zed::Os::Windows => extension_dir.clone(),
        _ => format!("{extension_dir}/kotlin-server-{version}"),
    };

    let binary_path = format!(
        "{target_dir}/bin/intellij-server{exe_suffix}",
        exe_suffix = match os {
            zed::Os::Windows => ".exe",
            _ => "",
        }
    );

    if !fs::metadata(&extension_dir).is_ok_and(|metadata| metadata.is_dir()) {
        let downloaded_file_type = match os {
            // `sit`은 사실 zip이다. JetBrains의 비밀은 캐묻지 않는다.
            zed::Os::Windows | zed::Os::Mac => zed::DownloadedFileType::Zip,
            zed::Os::Linux => zed::DownloadedFileType::GzipTar,
        };

        zed::download_file(&url, &extension_dir, downloaded_file_type)?;
        make_file_executable(&binary_path)?;
        remove_outdated_versions(&extension_dir)?;
    }

    Ok(binary_path)
}

/// 현재 버전 디렉토리를 제외한 이전 `kotlin-lsp-*` 다운로드 디렉토리를 지운다.
fn remove_outdated_versions(version_dir: &str) -> Result<()> {
    let entries = fs::read_dir(".").map_err(|e| format!("failed to list working directory {e}"))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("failed to load directory entry {e}"))?;
        if entry.file_name().to_str().is_none_or(|file_name| {
            file_name.starts_with(KotlinLsp::LANGUAGE_SERVER_ID) && file_name != version_dir
        }) {
            fs::remove_dir_all(entry.path()).ok();
        }
    }
    Ok(())
}
