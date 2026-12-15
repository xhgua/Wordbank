#!/usr/bin/env bash
# Wordbank 双端开发同步脚本（macOS / Linux）
# 用法：
#   ./scripts/sync.sh                       # 智能双向同步（有改动则测试->提交->拉取变基->推送；无改动则拉取最新）
#   ./scripts/sync.sh pull [--test]         # 拉取远端最新代码（--autostash + --rebase）
#   ./scripts/sync.sh push ["提交说明"] [--skip-test]  # 测试->提交->拉取变基->推送
#   ./scripts/sync.sh status                # 查看当前分支与远端同步状态

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

# 确保 cargo 在 PATH 中（兼容刚安装 rustup 的非交互 shell）
if [ -d "$HOME/.cargo/bin" ]; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

# 在 macOS 上自动继承系统代理（避免使用 HTTPS 远端时因未配置代理而超时）
if [ "$(uname -s)" = "Darwin" ] && [ -z "${https_proxy:-}" ] && [ -z "${HTTPS_PROXY:-}" ] && command -v scutil >/dev/null 2>&1; then
  PROXY_INFO="$(scutil --proxy 2>/dev/null || true)"
  if echo "$PROXY_INFO" | grep -q "HTTPSEnable : 1"; then
    PROXY_HOST="$(echo "$PROXY_INFO" | awk '/HTTPSProxy :/ {print $3; exit}')"
    PROXY_PORT="$(echo "$PROXY_INFO" | awk '/HTTPSPort :/ {print $3; exit}')"
    if [ -n "$PROXY_HOST" ] && [ -n "$PROXY_PORT" ]; then
      export http_proxy="http://${PROXY_HOST}:${PROXY_PORT}"
      export https_proxy="http://${PROXY_HOST}:${PROXY_PORT}"
    fi
  fi
fi

REMOTE="${WORDBANK_REMOTE:-origin}"
BRANCH="$(git symbolic-ref --short HEAD 2>/dev/null || git rev-parse --abbrev-ref HEAD)"
ACTION="sync"
COMMIT_MSG=""
SKIP_TEST=0
RUN_TEST_ON_PULL=0

if [ $# -gt 0 ]; then
  case "$1" in
    sync|pull|push|status|-h|--help)
      ACTION="$1"
      shift
      ;;
  esac
fi

while [ $# -gt 0 ]; do
  case "$1" in
    --skip-test)
      SKIP_TEST=1
      ;;
    --test)
      RUN_TEST_ON_PULL=1
      ;;
    -m|--message)
      shift
      COMMIT_MSG="${1:-}"
      ;;
    -h|--help)
      ACTION="help"
      ;;
    *)
      if [ -z "$COMMIT_MSG" ]; then
        COMMIT_MSG="$1"
      fi
      ;;
  esac
  shift
done

usage() {
  cat <<'EOF'
Wordbank 双端开发同步脚本（macOS / Linux）

用法：
  ./scripts/sync.sh                                  智能双向同步
  ./scripts/sync.sh pull [--test]                    拉取远端最新代码（rebase + autostash）
  ./scripts/sync.sh push ["提交说明"] [--skip-test]   运行测试、提交并推送到远端
  ./scripts/sync.sh status                           查看工作区与远端差异状态
EOF
}

if [ "$ACTION" = "help" ] || [ "$ACTION" = "-h" ] || [ "$ACTION" = "--help" ]; then
  usage
  exit 0
fi

if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "❌ 当前目录不是 Git 仓库：$ROOT" >&2
  exit 1
fi

run_tests() {
  if [ "$SKIP_TEST" -eq 1 ]; then
    echo "⚠️  已跳过 cargo test（--skip-test）"
    return 0
  fi
  if ! command -v cargo >/dev/null 2>&1; then
    echo "❌ 未找到 cargo，请先安装 Rust 工具链或加 --skip-test" >&2
    exit 1
  fi
  echo "==> 运行 cargo test..."
  cargo test
}

do_status() {
  echo "==> 获取远端状态 ($REMOTE/$BRANCH)..."
  git fetch "$REMOTE" --prune
  echo "当前分支: $BRANCH"
  if git rev-parse --verify "$REMOTE/$BRANCH" >/dev/null 2>&1; then
    COUNTS="$(git rev-list --left-right --count "$REMOTE/$BRANCH...HEAD")"
    BEHIND="$(echo "$COUNTS" | awk '{print $1}')"
    AHEAD="$(echo "$COUNTS" | awk '{print $2}')"
    echo "与 $REMOTE/$BRANCH 差异: 领先 $AHEAD 个提交 / 落后 $BEHIND 个提交"
  else
    echo "远端尚无分支 $REMOTE/$BRANCH"
  fi
  echo ""
  git status -sb
}

do_pull() {
  echo "==> 拉取 ${REMOTE}/${BRANCH}（rebase + autostash）..."
  git fetch "$REMOTE" --prune
  if git rev-parse --verify "$REMOTE/$BRANCH" >/dev/null 2>&1; then
    git pull --rebase --autostash "$REMOTE" "$BRANCH"
  else
    echo "ℹ️  远端尚无 ${REMOTE}/${BRANCH}，跳过 pull。"
  fi
  if [ "$RUN_TEST_ON_PULL" -eq 1 ]; then
    run_tests
  fi
  echo "✅ 同步拉取完成。最近 5 条提交："
  git log -n 5 --oneline
}

do_push() {
  local dirty
  dirty="$(git status --porcelain)"

  if [ -n "$dirty" ]; then
    run_tests
    echo "==> 暂存并提交本地改动..."
    git add -A
    if [ -z "$COMMIT_MSG" ]; then
      COMMIT_MSG="sync(macos): $(date '+%Y-%m-%d %H:%M:%S')"
    fi
    git commit -m "$COMMIT_MSG"
  else
    echo "ℹ️  工作区无未提交改动。"
  fi

  echo "==> 同步远端最新提交 ($REMOTE/$BRANCH)..."
  git fetch "$REMOTE" --prune
  if git rev-parse --verify "$REMOTE/$BRANCH" >/dev/null 2>&1; then
    git pull --rebase "$REMOTE" "$BRANCH"
  fi

  echo "==> 推送到 $REMOTE/$BRANCH..."
  git push -u "$REMOTE" "$BRANCH"
  echo "✅ 推送完成。"
}

case "$ACTION" in
  status)
    do_status
    ;;
  pull)
    do_pull
    ;;
  push)
    do_push
    ;;
  sync)
    if [ -n "$(git status --porcelain)" ]; then
      do_push
    else
      do_pull
      if git rev-parse --verify "$REMOTE/$BRANCH" >/dev/null 2>&1; then
        AHEAD="$(git rev-list --count "$REMOTE/$BRANCH..HEAD")"
        if [ "$AHEAD" -gt 0 ]; then
          echo "==> 检测到本地领先 $AHEAD 个提交，正在推送..."
          git push -u "$REMOTE" "$BRANCH"
        fi
      else
        git push -u "$REMOTE" "$BRANCH"
      fi
    fi
    ;;
  *)
    usage
    exit 1
    ;;
esac
