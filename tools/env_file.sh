#!/usr/bin/env bash
# Safe reader/decoder and atomic mode-600 writer for local secret files.
#
# Compose accepts unquoted, single-quoted, and double-quoted dotenv values.
# Sourcing the file with `.` would execute shell syntax in an operator value, so
# scripts read it through `qr_env_get` instead. `tools/secrets.sh` emits an
# unquoted value only for the safe URL-like set, single quotes when the value
# has no single quote, and double quotes with `\\`, `\"`, and `\$` escapes
# otherwise; this decoder accepts exactly those forms. `qr_write_file_mode600`
# refuses symlinks/non-regular targets and publishes through a sibling
# temporary so readers never observe a partial secret.

# Decode one dotenv value without executing shell syntax.
qr_env_decode() {
  local value=$1 body out char next i
  case "$value" in
    \'*)
      [ "${#value}" -ge 2 ] && [ "${value: -1}" = "'" ] || {
        echo "env_file: malformed single-quoted value" >&2
        return 1
      }
      body=${value:1:${#value}-2}
      case "$body" in
        *"'"*)
          echo "env_file: single-quoted value contains an unescaped quote" >&2
          return 1
          ;;
      esac
      printf '%s' "$body"
      ;;
    \"*)
      [ "${#value}" -ge 2 ] && [ "${value: -1}" = '"' ] || {
        echo "env_file: malformed double-quoted value" >&2
        return 1
      }
      body=${value:1:${#value}-2}
      out=""
      for ((i = 0; i < ${#body}; i++)); do
        char=${body:i:1}
        case "$char" in
          '\')
            i=$((i + 1))
            [ "$i" -lt "${#body}" ] || {
              echo "env_file: trailing backslash in value" >&2
              return 1
            }
            next=${body:i:1}
            case "$next" in
              '\' | '"' | '$') out+="$next" ;;
              *)
                echo "env_file: unsupported escape in double-quoted value" >&2
                return 1
                ;;
            esac
            ;;
          '"')
            echo "env_file: unescaped quote in double-quoted value" >&2
            return 1
            ;;
          *) out+="$char" ;;
        esac
      done
      printf '%s' "$out"
      ;;
    *)
      printf '%s' "$value"
      ;;
  esac
}

# Write stdin to TARGET as a mode-600 regular file through a sibling temporary.
# A symlink or non-regular existing target is refused before any bytes move.
qr_write_file_mode600() {
  local target=$1 dir base tmp
  dir=$(dirname -- "$target")
  base=$(basename -- "$target")
  if [ -L "$target" ] || { [ -e "$target" ] && [ ! -f "$target" ]; }; then
    echo "env_file: refusing $target: not a regular file" >&2
    return 1
  fi
  tmp=$(mktemp "${dir}/.${base}.tmp.XXXXXX") || return 1
  chmod 600 "$tmp" || {
    rm -f -- "$tmp"
    return 1
  }
  if ! cat > "$tmp"; then
    rm -f -- "$tmp"
    return 1
  fi
  if ! mv -f -- "$tmp" "$target"; then
    rm -f -- "$tmp"
    return 1
  fi
}

# Print the decoded value of KEY from FILE. Returns 1 when the file is
# unreadable, the key is absent, or the value is malformed.
qr_env_get() {
  local file=$1 key=$2 line found=0 value
  [ -r "$file" ] || {
    echo "env_file: cannot read $file" >&2
    return 1
  }
  while IFS= read -r line || [ -n "$line" ]; do
    case "$line" in
      '' | '#'*) continue ;;
    esac
    case "$line" in
      "$key="*)
        value=${line#*=}
        found=1
        break
        ;;
    esac
  done <"$file"
  if [ "$found" -ne 1 ]; then
    echo "env_file: $file has no $key" >&2
    return 1
  fi
  qr_env_decode "$value"
}
