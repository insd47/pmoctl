# pmoctl

PMOHUB 펌웨어를 쓰는 PMO 키보드의 OS 배열과 조명을 명령줄에서 바꾸는 도구입니다.

`pmoctl`은 키보드와 통신하는 일만 합니다. 키보드가 연결되거나 화면이 잠길 때 명령을 실행하는 일은 운영체제나 자동화 도구에 맡깁니다.

## 사용 조건

- PMOHUB 펌웨어. VIA 펌웨어는 이 프로토콜에 응답하지 않습니다.
- 유선 USB 연결
- macOS 또는 Windows

PMOKEY Aurora 80(`36B0:3004`, 펌웨어 `0x0113`)과 macOS에서 확인했습니다. 같은 프로토콜을 쓰는 다른 PMO 키보드와 Windows에서는 아직 확인하지 않았습니다.

> PMOHUB 펌웨어를 올리면 VIA를 쓸 수 없습니다. 펌웨어는 [WOBKEY 위키](https://wiki.wobkey.com/en/Products/PMOKEY-Aurora-80/Driver-Firmware)에서 받아, ESC를 누른 채 키보드를 연결하면 나타나는 드라이브에 복사해 주십시오.

## 설치

```sh
cargo install --git https://github.com/insd47/pmoctl
```

## 명령어

```sh
pmoctl status     # 키보드 정보, OS 배열, 영역별 조명 상태 출력
pmoctl os         # 현재 OS 배열 출력 (win 또는 mac)
pmoctl os mac     # Fn+S처럼 Mac 배열로 전환
pmoctl os win     # Fn+A처럼 Windows 배열로 전환
pmoctl light      # 영역별 조명 상태 출력
pmoctl light off  # 백라이트, 로고, 측면 조명을 모두 끄기
pmoctl light on   # 모든 조명을 다시 켜기
```

`light off`는 조명의 스위치만 끄므로, 밝기와 효과, 색상은 키보드에 그대로 남습니다. `light on`은 끄기 전의 모습으로 되돌립니다.

설정을 바꾸는 명령은 키보드의 설정 블록 전체를 읽고, 바꿀 값만 고친 뒤 다시 씁니다. 그 밖의 설정은 그대로 유지됩니다.

## 자동화 예시

Windows에서는 작업 스케줄러의 "워크스테이션 잠금 시"와 "워크스테이션 잠금 해제 시" 트리거에 `pmoctl light off`와 `pmoctl light on`을 등록할 수 있습니다.
