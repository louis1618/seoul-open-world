# 서울 오픈월드

실제 지도 자료로 만든 서울에서 걷고, 달리고, 나는 게임입니다. Rust와 Bevy 0.20으로 만들었습니다.

## 실행

```bash
cargo run --release -p seoul-open-world
```

Windows 배포판(폴더와 압축 파일)은 리눅스에서 mingw-w64로 만듭니다. 결과는 `dist/`에 놓입니다.

```bash
tools/package.sh
```

Windows에서 바로 지으려면 Rust(1.95 이상)를 설치한 뒤 위의 `cargo run --release`를 쓰면 됩니다.
`.cargo/config.toml`의 연결 설정은 `x86_64-pc-windows-gnu`에만 적용됩니다.

## 구성

| 자리 | 하는 일 |
| --- | --- |
| `crates/seoul-world` | 지도 자료 읽기, 지형·도로·건물·시설물 모양 만들기, 충돌, 길 찾기 |
| `crates/seoul-sim` | 자동차·비행기·걷기 물리, 자동 주행, 교통과 신호, 시민 |
| `crates/seoul-sound` | 엔진·바퀴·바람·비·도시 소리와 음악 합성 |
| `crates/game` | 화면, 입력, 메뉴, 지도, 날씨, 저장 |
| `tools` | 원본 자료를 게임 자료로 바꾸는 파이썬 스크립트 (번호 순서) |
| `docs` | 배포판에 들어가는 안내와 자료 출처 |

지도·물리·소리 크레이트는 Bevy에 기대지 않아 따로 시험할 수 있습니다.

## 시험

```bash
cargo test --release
```

길 구멍 찾기, 신호 지키기, 서울 네 곳의 긴 자동 주행, 이착륙, 첫 화면 카메라를 모두 확인합니다.

화면은 목록 파일로 찍어 볼 수 있습니다.

```bash
seoul --shots 목록.json 저장할_폴더 --size 1280x720
```

## 지키는 것

- 군사·보안 시설은 건물도 안쪽 길도 만들지 않는다 (`tools/04_tiles.py`의 `mil`, `SEC`).
- 가게·항공사·차 이름은 지어낸 것만 쓴다.
- 새 자료를 넣으면 `docs/자료와 라이선스.txt`에 출처와 조건을 적는다.
