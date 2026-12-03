#!/usr/bin/env bash
# 候補と三機の bundle を固定した後、Intel 上で同じ B0 比の short を一度開始する。
set -euo pipefail
candidate=${1:?確定した候補}
tree=${2:?確定した木}
bundle_sha=${3:?配布済みbundleのSHA-256}
[[ "$candidate" =~ ^[0-9a-f]{40}$ && "$tree" =~ ^[0-9a-f]{40}$ && "$bundle_sha" =~ ^[0-9a-f]{64}$ ]]
here=$(cd "$(dirname "$0")" && pwd)
test "$(shasum -a 256 "$here/$candidate.bundle" | cut -d' ' -f1)" = "$bundle_sha"
for name in short.sh start-short.sh; do
    digest=$(shasum -a 256 "$here/$name" | cut -d' ' -f1)
    ssh -o BatchMode=yes intelmacmini "set -eu
        cd ~/src/benitoite-m014/v10-c2-ops
        test -f $candidate.bundle.sha256
        test -f $name || (set -C; cat > $name)
        printf '%s  %s\n' $digest $name | sha256sum -c -
        bash -n $name" < "$here/$name"
done
ssh -o BatchMode=yes intelmacmini "cd ~/src/benitoite-m014/v10-c2-ops && bash start-short.sh $candidate $tree $bundle_sha"
