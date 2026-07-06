use zed::serde_json;
use zed::LanguageServerId;
use zed_extension_api::{self as zed, settings::LspSettings, Result};

mod server;

use server::KotlinLsp;

/// JetBrains 공식 Kotlin LSP(`kotlin-lsp`)만 제공하는 Zed 확장.
struct KotlinLspExtension {
    kotlin_lsp: Option<KotlinLsp>,
}

impl zed::Extension for KotlinLspExtension {
    fn new() -> Self {
        Self { kotlin_lsp: None }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        if language_server_id.as_ref() != KotlinLsp::LANGUAGE_SERVER_ID {
            return Err(format!(
                "Unrecognized language server for Kotlin: {language_server_id}"
            ));
        }

        // 사용자가 `lsp.kotlin-lsp.binary.path`로 직접 설치한 서버를 가리키면 그걸 쓴다.
        // (오프라인/수동설치 지원. 인자를 안 주면 `--stdio` 기본값.)
        if let Some(binary) = LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .ok()
            .and_then(|settings| settings.binary)
        {
            if let Some(path) = binary.path {
                return Ok(zed::Command {
                    command: path,
                    args: binary
                        .arguments
                        .unwrap_or_else(|| vec!["--stdio".to_string()]),
                    env: Default::default(),
                });
            }
        }

        let kotlin_lsp = self.kotlin_lsp.get_or_insert_with(KotlinLsp::new);
        let binary_path = kotlin_lsp.language_server_binary_path(language_server_id)?;
        Ok(zed::Command {
            command: binary_path,
            args: vec!["--stdio".to_string()],
            env: Default::default(),
        })
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        // 사용자가 준 initialization_options를 그대로 전달한다. kotlin-lsp가 요구하는
        // 구조를 강제하지 않는다.
        Ok(LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .ok()
            .and_then(|settings| settings.initialization_options))
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        // 사용자가 준 settings를 그대로 전달한다. kotlin-lsp는 `intellij.*`/`kotlinLSP.*`
        // 네임스페이스를 쓰므로, kotlin-language-server처럼 "kotlin" 키로 감싸지 않는다.
        Ok(LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .ok()
            .and_then(|settings| settings.settings))
    }
}

zed::register_extension!(KotlinLspExtension);
