#!/bin/bash
# 応答器を束縛の数ごとにメモリの上限つきで走らせ、最大常駐量・時間・応答の中身を記録する
# usage: measure_answer.sh <answer_proof_queries> <keepdir> <MemoryMax> <n...>
A=$1; K=$2; M=$3; shift 3
for n in "$@"; do
  d=$K/$n; rm -f $d/answers.json $d/time.txt
  systemd-run --user --scope -q -p MemoryMax=$M -p MemorySwapMax=0 \
    /usr/bin/time -v -o $d/time.txt $A $d/corpus.json $d/builtins.json $d/stdlib.json $d/queries-0/queries.json $d/answers.json 2> $d/answer.err
  c=$?
  rss=$(grep "Maximum resident" $d/time.txt | awk "{print \$NF}")
  wall=$(grep "Elapsed (wall" $d/time.txt | awk "{print \$NF}")
  sum=$( [ -s $d/answers.json ] && python3 -c "
import json,collections,sys
r=json.load(open(sys.argv[1]))['responses']
c=collections.Counter(x['status'] for x in r)
a=sum(len(x['actions']) for x in r); u=sum((x['usedOperations'] or 0) for x in r)
print('statuses',dict(c),'actions',a,'used',u,'maxUsed',max((x['usedOperations'] or 0) for x in r))" $d/answers.json; [ -s $d/answers.json ] && stat -c "bytes=%s" $d/answers.json)
  echo "n=$n exit=$c maxRssKB=$rss wall=$wall $sum $(tail -c 200 $d/answer.err | tr '\n' ' ')"
done
