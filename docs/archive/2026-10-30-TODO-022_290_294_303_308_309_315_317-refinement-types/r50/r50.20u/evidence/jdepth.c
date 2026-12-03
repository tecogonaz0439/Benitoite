/* JSON の容器の入れ子の最大の深さを測る（文字列の中の括弧は数えない）。 */
#include <stdio.h>
int main(int argc, char **argv) {
  for (int a = 1; a < argc; a++) {
    FILE *f = fopen(argv[a], "rb");
    if (!f) { printf("%s\tERR\n", argv[a]); continue; }
    static char buf[1 << 20];
    long depth = 0, best = 0, off = 0, best_off = 0; int in_str = 0, esc = 0; size_t n;
    while ((n = fread(buf, 1, sizeof buf, f)) > 0) {
      for (size_t i = 0; i < n; i++, off++) {
        char c = buf[i];
        if (in_str) { if (esc) esc = 0; else if (c == '\\') esc = 1; else if (c == '"') in_str = 0; continue; }
        if (c == '"') in_str = 1;
        else if (c == '[' || c == '{') { if (++depth > best) { best = depth; best_off = off; } }
        else if (c == ']' || c == '}') depth--;
      }
    }
    fclose(f);
    printf("%s\t%ld\t%ld\t%ld\n", argv[a], off, best, best_off);
  }
  return 0;
}
