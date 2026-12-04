# PeachLeaf

<p align="center">
  <img src="app-icon.png" alt="PeachLeaf 로고" width="128" height="128">
</p>

<p align="center">
  macOS를 위한 아름답고 가벼운 마크다운 스티커 노트 애플리케이션.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-macOS-lightgrey" alt="플랫폼">
  <img src="https://img.shields.io/badge/license-MIT-blue" alt="라이선스">
</p>

## 소개

PeachLeaf는 스티커 노트의 단순함과 마크다운의 강력함을 결합한 네이티브 macOS 애플리케이션입니다. 여러 개의 플로팅 노트 윈도우를 만들고, 외관을 커스터마이즈하며, 마크다운 포맷과 인라인 이미지로 생각을 정리하세요.

## 기능

### 📝 마크다운 편집
- 실시간 미리보기가 있는 완전한 마크다운 문법 지원
- CodeMirror 6를 사용한 문법 강조
- 편집 모드와 미리보기 모드 간 전환
- 500ms 디바운스 자동 저장

### 🖼️ 이미지 지원
- 클립보드에서 이미지 직접 붙여넣기 (⌘V)
- 노트에 이미지 드래그 앤 드롭
- 편집 중 인라인 이미지 미리보기
- 8방향 핸들로 이미지 크기 조정
- 크기 조정 시 종횡비 유지
- 노트와 함께 로컬에 저장되는 이미지

### 🎨 커스터마이징
- 사전 정의된 색상 팔레트에서 선택
- 배경색과 텍스트 색상 개별 설정
- 노트별 영구적인 색상 설정
- 글꼴 크기 조정 (5단계)

### 🪟 윈도우 관리
- 여러 개의 독립적인 노트 윈도우 생성
- 화면 어디든 윈도우 드래그
- 원하는 대로 노트 크기 조정
- 위치 영속성이 있는 멀티 모니터 지원
- 앱 실행 시 윈도우 자동 복원

### ⌨️ 키보드 단축키
- `⌘N` - 새 노트 생성
- `⌘W` - 현재 노트 닫기
- `⌘M` - 편집/미리보기 모드 토글
- `⌘V` - 클립보드에서 이미지 붙여넣기
- `⌘Z` / `⌘⇧Z` - 실행 취소 / 다시 실행
- `Delete` / `Backspace` - 선택한 이미지 삭제

## 설치

[v1.1.2](https://github.com/hada0127/peach-leaf/releases/tag/v1.1.2)는 Apple Silicon(macOS 27.2.1) 실제 회귀 테스트를 통과했습니다. 미저장 입력 직후 OS 종료(`close-app`), Cmd+Q, 두 노트를 수정한 상태에서 native/메뉴 중복 종료 모두 입력을 보존했습니다. 저장 실패 시 종료를 취소하고 기존 파일을 보존했으며, 쓰기 권한 복구 후 재시도에서 저장·종료했습니다. 메뉴 재시도는 기존 동일 메뉴 300ms debounce 구간 밖에서 검증했습니다. 재실행 시 두 창의 내용 복원도 통과했습니다. Apple Silicon과 Intel 앱·DMG 모두 **Developer ID Application: eunkyu lee (WBL49792F2)** 서명, Apple 공증 및 스테이플을 완료했습니다. 엄격한 서명 검사, Gatekeeper, 읽기 전용 DMG 복사·설치 검증을 통과했습니다. 목적별 native QA 8개가 통과했으며 최종 ARM 앱 실행 파일 해시가 실제 테스트한 앱과 일치합니다. [CHANGELOG](CHANGELOG.md)를 참고하세요.

v1.1.1의 OS 종료 유실 결함은 실제 검증한 사용자 정의 Cmd+Q 경로에서는 발생하지 않았습니다. v1.1.2로 업데이트하세요. v1.1.1을 계속 사용한다면 Cmd+Q로 종료하세요. Intel 실기기 실행과 로그아웃·시스템 종료의 연속 동작은 검증하지 않았습니다.

[v1.1.1](https://github.com/hada0127/peach-leaf/releases/tag/v1.1.1)은 Apple Silicon(`aarch64`)과 Intel(`x64`) DMG를 제공합니다. **Developer ID Application: eunkyu lee (WBL49792F2)**로 서명했으며, 두 앱과 DMG 모두 Apple 공증 및 스테이플을 완료했습니다. 엄격한 서명 검사, Gatekeeper, DMG 마운트 후 복사 검증을 통과했습니다. 이후 Apple Silicon 실제 QA에서 실행과 사용자 정의 Cmd+Q는 통과했지만 위의 OS 종료 결함을 발견했습니다. Intel 실제 실행 및 Dock Quit/로그아웃은 미검증입니다. 기존 Svelte 타입 검사 오류 7개는 남아 있으며, 네이티브 빌드와 JavaScript/Rust 회귀 테스트는 통과했습니다.

[릴리스](https://github.com/hada0127/peach-leaf/releases)에서 Mac에 맞는 DMG를 다운로드하세요. 해당 버전의 릴리스 노트에서 제공 아키텍처와 서명·공증 상태를 확인하세요. v1.1.0 및 그 이전 릴리스는 공증되지 않았습니다.

1. 제공되는 파일 중 Apple Silicon은 `aarch64`, Intel은 `x64`를 선택합니다.
2. DMG를 열고 PeachLeaf를 응용 프로그램 폴더로 드래그합니다.
3. 응용 프로그램에서 PeachLeaf를 엽니다. macOS에서 다운로드한 앱을 열 것인지 확인할 수 있습니다.

`SHA256SUMS`가 포함된 릴리스는 `shasum -a 256`으로 다운로드한 DMG의 해시를 계산하고 해당 항목과 비교하세요.

macOS가 앱을 차단하거나 손상되었다고 표시하면 실행을 중단하고 릴리스 노트를 확인하거나 [이슈를 등록](https://github.com/hada0127/peach-leaf/issues)하세요. 격리를 삭제하거나 서명을 덮어쓰거나 Gatekeeper를 끄지 마세요.

## 사용법

### 노트 생성하기

1. **첫 실행**: 기본 노트 윈도우가 나타납니다
2. **새 노트**: `⌘N`을 누르거나 메뉴에서 `File → New Note`를 선택합니다
3. **입력 시작**: 노트의 아무 곳이나 클릭하여 편집을 시작합니다

### 이미지 작업하기

#### 이미지 추가하기
- **붙여넣기**: 이미지를 복사하고 에디터에서 `⌘V`를 누릅니다
- **드래그 앤 드롭**: 이미지 파일을 노트에 직접 드래그합니다

#### 이미지 크기 조정하기
1. 이미지를 클릭하여 선택합니다
2. 8개의 크기 조정 핸들(모서리 또는 가장자리) 중 하나를 드래그합니다
3. 이미지는 종횡비를 유지합니다

#### 이미지 삭제하기
- 이미지를 클릭하여 선택합니다
- `Delete` 또는 `Backspace`를 누릅니다

### 색상 커스터마이징

1. 메뉴에서 `Color → Choose Color...`를 선택합니다
2. 색상 팔레트를 클릭합니다
3. 색상 선택기가 자동으로 닫힙니다

### 모드 전환하기

- **편집 모드**: 문법 강조가 있는 완전한 마크다운 편집
- **미리보기 모드**: 렌더링된 마크다운 보기
- 토글: `⌘M`을 누르거나 툴바의 모드 버튼을 클릭합니다

### 글꼴 크기

메뉴에서 `Font`를 선택하고 다음 중 하나를 선택합니다:
- Default (16px)
- Small (14px)
- Medium (18px)
- Large (20px)
- Extra Large (24px)

## 파일 저장소

모든 데이터는 홈 디렉토리에 로컬로 저장됩니다:

```
~/.peach-leaf/
├── state.json                    # 윈도우 위치 및 설정
└── notes/
    ├── note-1234567890.md        # 노트 내용
    └── images/
        └── note-1234567890/      # 이 노트의 이미지
            ├── image-1234567891.png
            └── image-1234567892.png
```

### 마크다운 형식

노트는 이미지에 대한 선택적 너비 주석과 함께 일반 마크다운 파일로 저장됩니다:

```markdown
# 내 노트

여기에 텍스트가 있습니다.

![image](./images/note-1234567890/image-1234567891.png)<!-- width:600 -->

더 많은 텍스트.
```

## 문제 해결

### 실행 시 노트가 복원되지 않음
- `~/.peach-leaf/state.json`이 존재하는지 확인합니다
- 파일 권한을 확인합니다
- 앱을 재시작해 봅니다

### 이미지가 표시되지 않음
- 이미지가 `~/.peach-leaf/notes/images/`에 있는지 확인합니다
- 마크다운 문법을 확인합니다: `![alt](./images/note-id/image.png)`
- 디스크에 이미지 파일이 존재하는지 확인합니다

### 앱이 실행되지 않음
- macOS 버전을 확인합니다 (macOS 10.15+ 필요)
- 공식 릴리스에서 DMG를 다시 다운로드하고 체크섬과 릴리스 노트를 확인합니다.

## 기술 스택

- **프론트엔드**: Svelte 5, TypeScript, Vite
- **에디터**: CodeMirror 6
- **백엔드**: Tauri 2.9, Rust
- **마크다운**: Marked 11.x
- **스타일링**: Svelte 스코프 스타일과 함께 CSS

## 기여하기

기여를 환영합니다! Pull Request를 자유롭게 제출해 주세요.

1. [저장소](https://github.com/hada0127/peach-leaf) 포크
2. 기능 브랜치 생성 (`git checkout -b feature/amazing-feature`)
3. 변경사항 커밋 (`git commit -m 'Add some amazing feature'`)
4. 브랜치에 푸시 (`git push origin feature/amazing-feature`)
5. Pull Request 열기

## 라이선스

이 프로젝트는 MIT 라이선스에 따라 라이선스가 부여됩니다 - 자세한 내용은 [LICENSE](LICENSE) 파일을 참조하세요.

## 감사의 말

- [Tauri](https://tauri.app/)로 구축되었습니다
- [CodeMirror](https://codemirror.net/)로 구동되는 마크다운 편집
- [Marked](https://marked.js.org/)를 사용한 마크다운 렌더링

## 지원

문제가 발생하거나 질문이 있으시면 [이슈를 열어주세요](https://github.com/hada0127/peach-leaf/issues).

---

macOS를 위해 ❤️로 만들어졌습니다
