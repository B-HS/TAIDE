#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MANIFEST="$ROOT/native/taide-native-app/Cargo.toml"
TARGET_DIR="$ROOT/experiments/native-shell-spike/target"
BINARY_NAME="taide-native-app"
WORK_DIR="${TAIDE_START_DIR:-/private/tmp/taide-checksheet}"

PROFILE="debug"
LOG_NAME="start"
SHOULD_BUILD=true
USES_REAL_DATA=false
FALLBACK_REGION=""
OPEN_PATHS=()

usage() {
    echo "사용법: ./start.sh [옵션] [열 폴더나 파일 ...]"
    echo "  Rust-native TAIDE 를 빌드하고 격리 데이터로 실행한다."
    echo ""
    echo "  --release      release 빌드로 실행한다 (기본은 개발 빌드)"
    echo "  --no-build     빌드를 건너뛰고 이미 있는 실행 파일을 쓴다"
    echo "  --log <이름>   stderr 를 <작업 폴더>/logs/<이름>.log 에 덧붙인다 (기본 start)"
    echo "  --real-data    --data-dir 없이 실행한다. 실제 사용자 데이터와 실제 Keychain 을 쓴다"
    echo "  --fallback <영역>  장애 경계 fallback 화면을 보기 위해 inspection 빌드로 실행하고 그 영역의"
    echo "                 첫 그리기에서 한 번 panic 을 일으킨다. 영역: editorArea(처음 그린 pane 의 탭 내용,"
    echo "                 텍스트 편집기·Diff·ClaudeDiff 포함 모든 종류), editorArea.project, sidebarPanel,"
    echo "                 statusBar, app"
    echo "  -h, --help     이 도움말"
    echo ""
    echo "  작업 폴더: $WORK_DIR (TAIDE_START_DIR 로 바꿀 수 있고 절대 경로여야 한다)"
    echo "    data/    격리 데이터 (--data-dir)"
    echo "    claude/  CLAUDE_CONFIG_DIR (IDE lockfile 이 실제 ~/.claude 에 생기지 않게 한다)"
    echo "    logs/    stderr 로그"
}

while [ $# -gt 0 ]; do
    case "$1" in
        --release)
            PROFILE="release"
            ;;
        --no-build)
            SHOULD_BUILD=false
            ;;
        --real-data)
            USES_REAL_DATA=true
            ;;
        --log)
            if [ $# -lt 2 ]; then
                echo "--log 뒤에 이름이 필요하다" >&2
                exit 2
            fi
            LOG_NAME="$2"
            shift
            ;;
        --fallback)
            if [ $# -lt 2 ]; then
                echo "--fallback 뒤에 영역 이름이 필요하다" >&2
                exit 2
            fi
            case "$2" in
                editorArea | editorArea.project | sidebarPanel | statusBar | app)
                    FALLBACK_REGION="errorBoundary.$2"
                    ;;
                *)
                    echo "알 수 없는 영역: $2 (editorArea, editorArea.project, sidebarPanel, statusBar, app)" >&2
                    exit 2
                    ;;
            esac
            shift
            ;;
        -h | --help)
            usage
            exit 0
            ;;
        --*)
            echo "알 수 없는 옵션: $1" >&2
            usage >&2
            exit 2
            ;;
        /*)
            OPEN_PATHS+=("$1")
            ;;
        *)
            OPEN_PATHS+=("$PWD/$1")
            ;;
    esac
    shift
done

if [ -n "$FALLBACK_REGION" ] && [ "$SHOULD_BUILD" = false ]; then
    echo "--fallback 은 inspection 빌드가 필요하므로 --no-build 와 함께 쓸 수 없다" >&2
    exit 2
fi
if [ -n "$FALLBACK_REGION" ] && [ "$USES_REAL_DATA" = true ]; then
    echo "--fallback 은 격리 데이터로만 실행한다 (--real-data 와 함께 쓸 수 없다)" >&2
    exit 2
fi

case "$WORK_DIR" in
    /*) ;;
    *)
        echo "작업 폴더는 절대 경로여야 한다: $WORK_DIR" >&2
        exit 2
        ;;
esac

BINARY="$TARGET_DIR/$PROFILE/$BINARY_NAME"

if [ "$SHOULD_BUILD" = true ]; then
    BUILD_ARGS=(build --manifest-path "$MANIFEST" --bin "$BINARY_NAME" --locked --offline --target-dir "$TARGET_DIR")
    if [ "$PROFILE" = "release" ]; then
        BUILD_ARGS+=(--release)
    fi
    if [ -n "$FALLBACK_REGION" ]; then
        BUILD_ARGS+=(--features inspection)
    fi
    echo "빌드: $PROFILE"
    cargo "${BUILD_ARGS[@]}"
fi

if [ ! -x "$BINARY" ]; then
    echo "실행 파일이 없다: $BINARY (--no-build 를 빼고 다시 실행한다)" >&2
    exit 1
fi

mkdir -p "$WORK_DIR/data" "$WORK_DIR/claude" "$WORK_DIR/logs"
LOG_FILE="$WORK_DIR/logs/$LOG_NAME.log"

RUN_ARGS=()
if [ "$USES_REAL_DATA" = true ]; then
    echo "주의: 실제 사용자 데이터(~/Library/Application Support/net.gumyo.taide)와 실제 Keychain 으로 실행한다"
else
    RUN_ARGS+=(--data-dir "$WORK_DIR/data")
    export CLAUDE_CONFIG_DIR="$WORK_DIR/claude"
    echo "격리 데이터: $WORK_DIR/data"
fi
if [ ${#OPEN_PATHS[@]} -gt 0 ]; then
    RUN_ARGS+=("${OPEN_PATHS[@]}")
fi

if [ -n "$FALLBACK_REGION" ]; then
    export TAIDE_NATIVE_PAINT_PANIC="$FALLBACK_REGION"
    echo "fallback 유발: $FALLBACK_REGION (inspection 빌드, 다음 일반 실행 때 다시 빌드된다)"
fi

echo "로그: $LOG_FILE"
EXIT_CODE=0
if [ ${#RUN_ARGS[@]} -gt 0 ]; then
    "$BINARY" "${RUN_ARGS[@]}" 2>>"$LOG_FILE" || EXIT_CODE=$?
else
    "$BINARY" 2>>"$LOG_FILE" || EXIT_CODE=$?
fi
echo "exit=$EXIT_CODE"
exit "$EXIT_CODE"
