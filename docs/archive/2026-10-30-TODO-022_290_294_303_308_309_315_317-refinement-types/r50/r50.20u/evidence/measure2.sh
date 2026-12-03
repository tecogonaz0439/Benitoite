#!/bin/bash
# 応答器を MemoryMax の下で走らせ、最大常駐量・時間・応答の要約を一行で出す
# usage: [R50U_*=…] measure2.sh <answer_proof_queries> <tag> <dir...>
#   <dir> は corpus.json builtins.json stdlib.json queries-0/queries.json を持つ置き場
A=$1; T=$2; shift 2
for d in "$@"; do
  o=$d/answers-$T.json
  systemd-run --user --scope -q -p MemoryMax=16G -p MemorySwapMax=0 \
    /usr/bin/time -v -o $d/time-$T.txt $A $d/corpus.json $d/builtins.json $d/stdlib.json $d/queries-0/queries.json $o 2> $d/err-$T.txt
  c=$?
  rss=$(grep "Maximum resident" $d/time-$T.txt | awk '{print $NF}')
  wall=$(grep "Elapsed (wall" $d/time-$T.txt | awk '{print $NF}')
  sum=$( [ -s $o ] && python3 -c "
import json,collections,sys
r=json.load(open(sys.argv[1]))['responses']
c=collections.Counter(x['status'] for x in r)
print('statuses',dict(c),'actions',sum(len(x['actions']) for x in r),'used',sum((x['usedOperations'] or 0) for x in r),'maxUsed',max((x['usedOperations'] or 0) for x in r))" $o; [ -s $o ] && stat -c "bytes=%s" $o)
  echo "$T $d exit=$c maxRssKB=$rss wall=$wall $sum $(tail -c 160 $d/err-$T.txt | tr '\n' ' ')"
done
