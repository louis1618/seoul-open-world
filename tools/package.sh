#!/bin/bash
# Windows 배포 폴더와 압축 파일을 만든다: tools/package.sh [빌드 폴더]
set -e
cd "$(dirname "$0")/.."
T=${1:-/home/user/target-win}; D="dist/서울 오픈월드"
CARGO_TARGET_DIR=$T cargo build --release --target x86_64-pc-windows-gnu -p seoul-open-world
rm -rf dist; mkdir -p "$D"
cp $T/x86_64-pc-windows-gnu/release/seoul.exe "$D/"
cp -r assets "$D/assets"
for f in "읽어 보세요" "자료와 라이선스" "참고 사진" "지하철 출구" "실제 이름"; do { printf '\xef\xbb\xbf'; sed 's/$/\r/' "docs/$f.txt"; } > "$D/$f.txt"; done
python3 tools/12_licenses.py "$D/라이브러리 라이선스.txt" | head -1
{ printf '\r\n\r\n==============================================================================\r\nMicrosoft Rocketbox Avatar Library\r\n------------------------------------------------------------------------------\r\n'; sed 's/$/\r/' docs/rocketbox-license.txt; } >> "$D/라이브러리 라이선스.txt"
python3 - <<'P'
import zipfile, os
r="dist"; z=zipfile.ZipFile("dist/seoul-open-world-windows.zip","w",zipfile.ZIP_DEFLATED,compresslevel=9)
for d,_,fs in os.walk(r+"/서울 오픈월드"):
    for f in sorted(fs): p=os.path.join(d,f); z.write(p,os.path.relpath(p,r),compress_type=zipfile.ZIP_STORED if f.endswith((".jpg",".png",".ogg")) else zipfile.ZIP_DEFLATED)
z.close(); print("압축", os.path.getsize("dist/seoul-open-world-windows.zip")//2**20, "MB")
P
