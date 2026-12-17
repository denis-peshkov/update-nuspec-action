#!/usr/bin/env bash
set -euo pipefail

usage() {
  echo "Usage: $0 <version> <windows-zip> <repo-root> <output-dir>" >&2
  echo "Preview: set CHANNEL=preview plus COMMIT_SHA, BRANCH, and CI_RUN_URL." >&2
  exit 1
}

VERSION="${1:-}"
WINDOWS_ZIP="${2:-}"
REPO_ROOT="${3:-}"
OUTPUT_DIR="${4:-}"
CHANNEL="${CHANNEL:-release}"
COMMIT_SHA="${COMMIT_SHA:-}"
BRANCH="${BRANCH:-}"
CI_RUN_URL="${CI_RUN_URL:-}"
GITHUB_REPO="${GITHUB_REPOSITORY:-denis-peshkov/update-nuspec-action}"

if [[ -z "${VERSION}" || -z "${WINDOWS_ZIP}" || -z "${REPO_ROOT}" || -z "${OUTPUT_DIR}" ]]; then
  usage
fi

if [[ ! -f "${WINDOWS_ZIP}" ]]; then
  echo "Windows release archive not found: ${WINDOWS_ZIP}" >&2
  exit 1
fi

TEMPLATE_DIR="${REPO_ROOT}/distribution/chocolatey/update-nuspec"
NUSPEC_TEMPLATE="${TEMPLATE_DIR}/update-nuspec.nuspec"
LICENSE_TXT="${TEMPLATE_DIR}/tools/LICENSE.txt"

if [[ ! -f "${NUSPEC_TEMPLATE}" ]]; then
  echo "Chocolatey template not found: ${NUSPEC_TEMPLATE}" >&2
  exit 1
fi

if [[ ! -f "${LICENSE_TXT}" ]]; then
  echo "LICENSE.txt not found: ${LICENSE_TXT}" >&2
  exit 1
fi

if [[ "${CHANNEL}" == "preview" ]]; then
  VERIFICATION_TEMPLATE="${TEMPLATE_DIR}/tools/VERIFICATION-preview.txt"
  if [[ -z "${COMMIT_SHA}" || -z "${BRANCH}" || -z "${CI_RUN_URL}" ]]; then
    echo "Preview packaging requires COMMIT_SHA, BRANCH, and CI_RUN_URL." >&2
    exit 1
  fi
else
  VERIFICATION_TEMPLATE="${TEMPLATE_DIR}/tools/VERIFICATION.txt"
fi

if [[ ! -f "${VERIFICATION_TEMPLATE}" ]]; then
  echo "VERIFICATION template not found: ${VERIFICATION_TEMPLATE}" >&2
  exit 1
fi

STAGING="${OUTPUT_DIR}/staging"
rm -rf "${STAGING}"
mkdir -p "${STAGING}/tools" "${OUTPUT_DIR}"

cp "${NUSPEC_TEMPLATE}" "${STAGING}/update-nuspec.nuspec"
cp "${TEMPLATE_DIR}/tools/"*.ps1 "${STAGING}/tools/"
cp "${LICENSE_TXT}" "${STAGING}/tools/LICENSE.txt"

# Compare extracted bytes to the ZIP entry CRC32. Existence alone is not integrity.
# Fail if python3 is missing or CRC cannot be read / does not match.
verify_update_nuspec_exe_crc() {
  local zip_path="$1"
  local exe_path="$2"

  if ! command -v python3 >/dev/null 2>&1; then
    echo "python3 is required to verify update-nuspec.exe CRC against ${zip_path}" >&2
    exit 1
  fi

  python3 - "${zip_path}" "${exe_path}" <<'PY'
import sys
import zipfile
import zlib
from pathlib import Path

zip_path, exe_path = sys.argv[1], sys.argv[2]
exe = Path(exe_path)
if not exe.is_file():
    print(f"missing extracted file: {exe_path}", file=sys.stderr)
    sys.exit(1)

file_crc = zlib.crc32(exe.read_bytes()) & 0xFFFFFFFF
with zipfile.ZipFile(zip_path) as archive:
    matches = [
        info
        for info in archive.infolist()
        if not info.is_dir()
        and info.filename.replace("\\", "/").rsplit("/", 1)[-1] == "update-nuspec.exe"
    ]
    if not matches:
        print(f"update-nuspec.exe not found in archive: {zip_path}", file=sys.stderr)
        sys.exit(1)
    expected = matches[0].CRC & 0xFFFFFFFF

if file_crc != expected:
    print(
        f"CRC mismatch for update-nuspec.exe: file={file_crc:08x} zip={expected:08x}",
        file=sys.stderr,
    )
    sys.exit(1)

print(f"CRC OK for update-nuspec.exe ({expected:08x})")
PY
}

# windows-latest Git Bash has no unzip; prefer unzip on Linux, else tar/PowerShell.
if command -v unzip >/dev/null 2>&1; then
  unzip -j -o "${WINDOWS_ZIP}" "update-nuspec.exe" -d "${STAGING}/tools/"
elif tar -xf "${WINDOWS_ZIP}" -C "${STAGING}/tools/" "update-nuspec.exe" 2>/dev/null; then
  :
else
  extract_dir="${STAGING}/tools/_zip"
  mkdir -p "${extract_dir}"
  zip_path="${WINDOWS_ZIP}"
  dest_path="${extract_dir}"
  if command -v cygpath >/dev/null 2>&1; then
    zip_path="$(cygpath -w "${WINDOWS_ZIP}")"
    dest_path="$(cygpath -w "${extract_dir}")"
  fi
  # Pass paths via env — do not embed in -Command (apostrophes would break/inject).
  CHOCO_ZIP_PATH="${zip_path}" CHOCO_DEST_PATH="${dest_path}" powershell -NoProfile -Command \
    'Expand-Archive -LiteralPath $env:CHOCO_ZIP_PATH -DestinationPath $env:CHOCO_DEST_PATH -Force'
  if [[ -f "${extract_dir}/update-nuspec.exe" ]]; then
    mv -f "${extract_dir}/update-nuspec.exe" "${STAGING}/tools/"
  else
    found="$(find "${extract_dir}" -type f -name 'update-nuspec.exe' | head -n 1 || true)"
    if [[ -n "${found}" ]]; then
      mv -f "${found}" "${STAGING}/tools/"
    fi
  fi
  rm -rf "${extract_dir}"
fi

if [[ ! -f "${STAGING}/tools/update-nuspec.exe" ]]; then
  echo "update-nuspec.exe not found in ${WINDOWS_ZIP}" >&2
  exit 1
fi

verify_update_nuspec_exe_crc "${WINDOWS_ZIP}" "${STAGING}/tools/update-nuspec.exe"

if command -v sha256sum >/dev/null 2>&1; then
  EXE_SHA256="$(sha256sum "${STAGING}/tools/update-nuspec.exe" | awk '{print toupper($1)}')"
else
  EXE_SHA256="$(shasum -a 256 "${STAGING}/tools/update-nuspec.exe" | awk '{print toupper($1)}')"
fi

if [[ "${CHANNEL}" == "preview" ]]; then
  SOURCE_ARCHIVE_URL="https://github.com/${GITHUB_REPO}/archive/${COMMIT_SHA}.tar.gz"
  perl -pe \
    "s|__COMMIT_SHA__|${COMMIT_SHA}|g; s|__BRANCH__|${BRANCH}|g; s|__CI_RUN_URL__|${CI_RUN_URL}|g; s|__SOURCE_ARCHIVE_URL__|${SOURCE_ARCHIVE_URL}|g; s|__EXE_SHA256__|${EXE_SHA256}|g" \
    "${VERIFICATION_TEMPLATE}" > "${STAGING}/tools/VERIFICATION.txt"
else
  RELEASE_URL="https://github.com/${GITHUB_REPO}/releases/download/v${VERSION}/update-nuspec-${VERSION}-x86_64-pc-windows-msvc.zip"
  perl -pe "s|__RELEASE_URL__|${RELEASE_URL}|g; s|__EXE_SHA256__|${EXE_SHA256}|g" \
    "${VERIFICATION_TEMPLATE}" > "${STAGING}/tools/VERIFICATION.txt"
fi

perl -pi -e "s|<version>.*</version>|<version>${VERSION}</version>|" "${STAGING}/update-nuspec.nuspec"

if ! command -v choco >/dev/null 2>&1; then
  echo "Chocolatey CLI (choco) is required to pack packages with Chocolatey nuspec metadata." >&2
  echo "Run on windows-latest in CI, or install choco locally." >&2
  exit 1
fi

choco pack "${STAGING}/update-nuspec.nuspec" \
  --version="${VERSION}" \
  --outputdirectory="${OUTPUT_DIR}"

echo "Packed Chocolatey package: ${OUTPUT_DIR}/update-nuspec.${VERSION}.nupkg"
