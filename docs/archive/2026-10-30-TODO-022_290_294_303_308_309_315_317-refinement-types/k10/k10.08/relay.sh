#!/bin/bash
# 取りまとめの中継端末で使う。tar は中継端末のディスクに置かない。
set -euo pipefail
S=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
dry=0
if [[ ${1:-} == --dry-run ]]; then dry=1; shift; fi
if [[ ${1:-} == --help ]]; then
    echo "使い方: bash relay.sh [--dry-run] packs|results LOG_DIRECTORY"
    exit 0
fi
[[ $# == 2 ]] || exit 2
action=$1
logs=$2
# リモートの HOME を使う。指定があれば、制御端末の HOME を足さずリモートに同じ絶対パスを渡す。
if [[ -n ${K10_REPO:-} ]]; then
    [[ $K10_REPO == /* ]] || { echo "K10_REPO は各機で同じ絶対パスを指定する" >&2; exit 2; }
    quoted=${K10_REPO//\'/\'\\\'\'}
    root="'$quoted/target/fconn-k10.08'"
else
    root='"$HOME/src/benitoite-m014/k10.08/target/fconn-k10.08"'
fi
for node in m1macmini intelmacmini; do
    case "$action" in
        packs)
            sender=mpgz690edgew
            receiver=$node
            paths="pack-$node pack-$node.tree.json launch-review.json body-limits.json"
            destination=$root
            check="test ! -e pack-$node && test ! -e pack-$node.tree.json"
            ;;
        results)
            sender=$node
            receiver=mpgz690edgew
            paths="results-$node results-$node.tree.json"
            destination=$root/incoming
            check="test ! -e results-$node && test ! -e results-$node.tree.json"
            ;;
        *) exit 2;;
    esac
    copy=(bash -o pipefail -c 'ssh "$1" "$2" | ssh "$3" "$4"' relay "$sender"
          "cd $root && COPYFILE_DISABLE=1 tar cf - $paths" "$receiver"
          "mkdir -p $destination && cd $destination && $check && tar xf -")
    if [[ $dry == 1 ]]; then
        LC_ALL=C bash -c 'printf "%q " "$@"; printf "\n"' dry \
            python3 -B "$S/observe.py" stage "$logs/$action-$node" -- "${copy[@]}"
    else
        python3 -B "$S/observe.py" stage "$logs/$action-$node" -- "${copy[@]}"
    fi
done
