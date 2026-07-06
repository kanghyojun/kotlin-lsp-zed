# kotlin-lsp-zed

[Zed](https://zed.dev)에서 JetBrains 공식 **Kotlin LSP**([kotlin-lsp](https://github.com/Kotlin/kotlin-lsp))를
쓰기 위한 확장입니다.

이 확장은 kotlin-lsp **하나만** 제공합니다. 예전 비공식 서버인
[kotlin-language-server](https://github.com/fwcd/kotlin-language-server)는 포함하지 않습니다.

## 무엇을 해주나

확장을 켜면 kotlin-lsp가 자동으로 내려받아지고(플랫폼에 맞는 standalone 아카이브),
`bin/intellij-server --stdio`로 실행되어 Zed와 stdio로 통신합니다. 버전은 kotlin-lsp
저장소의 `RELEASES.md`에서 최신 것을 읽어옵니다.

kotlin-lsp가 지원하는 기능(IntelliJ 기반):

- IntelliJ 기반 코드 완성(completion)
- 정의/참조 탐색, hover, 문서
- Rename 리팩터링
- Organize imports 등 코드 액션
- 시맨틱 하이라이팅
- 코드 포매팅, 코드 폴딩, Call Hierarchy
- JVM 프로젝트 빌드 시스템 인식: Gradle, Maven (Android Gradle Plugin은 실험적)

## 알려진 한계

- **진단(diagnostics)이 표시되지 않습니다.** kotlin-lsp는 진단을 pull 방식으로 제공하는데,
  Zed는 push 방식을 기대합니다. 이건 서버/에디터 구현 차이라 확장에서 고칠 수 없습니다.
  navigation·completion·find references·organize imports 같은 기능은 정상 동작합니다.
- kotlin-lsp는 아직 **Alpha** 단계입니다.
- x86(32-bit) 아키텍처는 지원하지 않습니다.

## 설치

Zed extensions에 아직 올라가 있지 않다면 dev extension으로 설치합니다.

1. 이 저장소를 클론합니다.
2. Zed에서 `zed: install dev extension`을 실행하고 이 디렉토리를 고릅니다.
3. Kotlin 파일(.kt/.kts)을 열면 서버가 자동으로 설치·실행됩니다.

## 설정

### 워크스페이스 설정 통과

`lsp.kotlin-lsp.settings`에 넣은 값은 그대로 서버에 전달됩니다. kotlin-lsp는
`intellij.*`(구 `kotlinLSP.*`) 네임스페이스를 씁니다. 예:

```json
{
  "lsp": {
    "kotlin-lsp": {
      "settings": {
        "intellij": {
          "jdkForSymbolResolution": "/path/to/jdk"
        }
      }
    }
  }
}
```

`initialization_options`도 마찬가지로 통과됩니다:

```json
{
  "lsp": {
    "kotlin-lsp": {
      "initialization_options": {}
    }
  }
}
```

### 수동 설치본/오프라인 사용

자동 다운로드 대신 직접 설치한 서버를 쓰려면 `binary.path`를 지정합니다. 인자를 안 주면
`--stdio`가 기본으로 붙습니다.

```json
{
  "lsp": {
    "kotlin-lsp": {
      "binary": {
        "path": "/path/to/kotlin-lsp/bin/intellij-server",
        "arguments": ["--stdio"]
      }
    }
  }
}
```

## 빌드

```bash
rustup target add wasm32-wasip1
cargo build --release --target wasm32-wasip1
```

## 라이선스

확장 코드는 MIT입니다(LICENSE 참고). 내려받는 kotlin-lsp 서버 자체는 JetBrains의
라이선스를 따릅니다.
