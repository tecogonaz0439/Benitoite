# 使い方: . w.sh; W hdr name 'body'
# 前置きの宣言は rv-e-probes/headers/<hdr>.txt にある。HEADERS にその置き場を渡す。
W(){ cat "${HEADERS:?set HEADERS to rv-e-probes/headers}/$1.txt" > $2.bnt; printf '%s\n' "$3" >> $2.bnt; }
