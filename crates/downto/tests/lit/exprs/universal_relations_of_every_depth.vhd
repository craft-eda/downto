-- Every relational operator between universal expressions of depth one
-- to three: the universal relation converts nothing, while the INTEGER one
-- would convert literals below it, so the universal one is chosen (LRM
-- 9.3.6). The right operand of "**" is INTEGER in every interpretation, so
-- its conversion decides nothing. Both reference tools accept every row.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 40..49 1 + 2 = 3 : std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 40..45 1 + 2 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 40..41 1 : universal_integer
-- CHECK-NEXT: 44..45 2 : universal_integer
-- CHECK-NEXT: 48..49 3 : universal_integer
-- CHECK-NEXT: 78..91 2 * 3 = 1 + 4 : std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 78..83 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 78..79 2 : universal_integer
-- CHECK-NEXT: 82..83 3 : universal_integer
-- CHECK-NEXT: 86..91 1 + 4 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 86..87 1 : universal_integer
-- CHECK-NEXT: 90..91 4 : universal_integer
-- CHECK-NEXT: 120..144 (1 + 2) * 3 = 2 ** 3 - 1 : std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 120..131 (1 + 2) * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 120..127 (1 + 2) : universal_integer
-- CHECK-NEXT: 121..126 1 + 2 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 121..122 1 : universal_integer
-- CHECK-NEXT: 125..126 2 : universal_integer
-- CHECK-NEXT: 130..131 3 : universal_integer
-- CHECK-NEXT: 134..144 2 ** 3 - 1 : universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 134..140 2 ** 3 : universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- CHECK-NEXT: 134..135 2 : universal_integer
-- CHECK-NEXT: 139..140 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 143..144 1 : universal_integer
-- CHECK-NEXT: 173..183 1 + 2 /= 3 : std.standard.boolean via implicit "/=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 173..178 1 + 2 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 173..174 1 : universal_integer
-- CHECK-NEXT: 177..178 2 : universal_integer
-- CHECK-NEXT: 182..183 3 : universal_integer
-- CHECK-NEXT: 212..226 2 * 3 /= 1 + 4 : std.standard.boolean via implicit "/=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 212..217 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 212..213 2 : universal_integer
-- CHECK-NEXT: 216..217 3 : universal_integer
-- CHECK-NEXT: 221..226 1 + 4 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 221..222 1 : universal_integer
-- CHECK-NEXT: 225..226 4 : universal_integer
-- CHECK-NEXT: 255..280 (1 + 2) * 3 /= 2 ** 3 - 1 : std.standard.boolean via implicit "/=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 255..266 (1 + 2) * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 255..262 (1 + 2) : universal_integer
-- CHECK-NEXT: 256..261 1 + 2 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 256..257 1 : universal_integer
-- CHECK-NEXT: 260..261 2 : universal_integer
-- CHECK-NEXT: 265..266 3 : universal_integer
-- CHECK-NEXT: 270..280 2 ** 3 - 1 : universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 270..276 2 ** 3 : universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- CHECK-NEXT: 270..271 2 : universal_integer
-- CHECK-NEXT: 275..276 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 279..280 1 : universal_integer
-- CHECK-NEXT: 309..318 1 + 2 < 3 : std.standard.boolean via implicit "<" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 309..314 1 + 2 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 309..310 1 : universal_integer
-- CHECK-NEXT: 313..314 2 : universal_integer
-- CHECK-NEXT: 317..318 3 : universal_integer
-- CHECK-NEXT: 347..360 2 * 3 < 1 + 4 : std.standard.boolean via implicit "<" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 347..352 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 347..348 2 : universal_integer
-- CHECK-NEXT: 351..352 3 : universal_integer
-- CHECK-NEXT: 355..360 1 + 4 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 355..356 1 : universal_integer
-- CHECK-NEXT: 359..360 4 : universal_integer
-- CHECK-NEXT: 389..413 (1 + 2) * 3 < 2 ** 3 - 1 : std.standard.boolean via implicit "<" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 389..400 (1 + 2) * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 389..396 (1 + 2) : universal_integer
-- CHECK-NEXT: 390..395 1 + 2 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 390..391 1 : universal_integer
-- CHECK-NEXT: 394..395 2 : universal_integer
-- CHECK-NEXT: 399..400 3 : universal_integer
-- CHECK-NEXT: 403..413 2 ** 3 - 1 : universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 403..409 2 ** 3 : universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- CHECK-NEXT: 403..404 2 : universal_integer
-- CHECK-NEXT: 408..409 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 412..413 1 : universal_integer
-- CHECK-NEXT: 442..452 1 + 2 <= 3 : std.standard.boolean via implicit "<=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 442..447 1 + 2 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 442..443 1 : universal_integer
-- CHECK-NEXT: 446..447 2 : universal_integer
-- CHECK-NEXT: 451..452 3 : universal_integer
-- CHECK-NEXT: 482..496 2 * 3 <= 1 + 4 : std.standard.boolean via implicit "<=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 482..487 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 482..483 2 : universal_integer
-- CHECK-NEXT: 486..487 3 : universal_integer
-- CHECK-NEXT: 491..496 1 + 4 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 491..492 1 : universal_integer
-- CHECK-NEXT: 495..496 4 : universal_integer
-- CHECK-NEXT: 526..551 (1 + 2) * 3 <= 2 ** 3 - 1 : std.standard.boolean via implicit "<=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 526..537 (1 + 2) * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 526..533 (1 + 2) : universal_integer
-- CHECK-NEXT: 527..532 1 + 2 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 527..528 1 : universal_integer
-- CHECK-NEXT: 531..532 2 : universal_integer
-- CHECK-NEXT: 536..537 3 : universal_integer
-- CHECK-NEXT: 541..551 2 ** 3 - 1 : universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 541..547 2 ** 3 : universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- CHECK-NEXT: 541..542 2 : universal_integer
-- CHECK-NEXT: 546..547 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 550..551 1 : universal_integer
-- CHECK-NEXT: 581..590 1 + 2 > 3 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 581..586 1 + 2 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 581..582 1 : universal_integer
-- CHECK-NEXT: 585..586 2 : universal_integer
-- CHECK-NEXT: 589..590 3 : universal_integer
-- CHECK-NEXT: 620..633 2 * 3 > 1 + 4 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 620..625 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 620..621 2 : universal_integer
-- CHECK-NEXT: 624..625 3 : universal_integer
-- CHECK-NEXT: 628..633 1 + 4 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 628..629 1 : universal_integer
-- CHECK-NEXT: 632..633 4 : universal_integer
-- CHECK-NEXT: 663..687 (1 + 2) * 3 > 2 ** 3 - 1 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 663..674 (1 + 2) * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 663..670 (1 + 2) : universal_integer
-- CHECK-NEXT: 664..669 1 + 2 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 664..665 1 : universal_integer
-- CHECK-NEXT: 668..669 2 : universal_integer
-- CHECK-NEXT: 673..674 3 : universal_integer
-- CHECK-NEXT: 677..687 2 ** 3 - 1 : universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 677..683 2 ** 3 : universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- CHECK-NEXT: 677..678 2 : universal_integer
-- CHECK-NEXT: 682..683 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 686..687 1 : universal_integer
-- CHECK-NEXT: 717..727 1 + 2 >= 3 : std.standard.boolean via implicit ">=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 717..722 1 + 2 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 717..718 1 : universal_integer
-- CHECK-NEXT: 721..722 2 : universal_integer
-- CHECK-NEXT: 726..727 3 : universal_integer
-- CHECK-NEXT: 757..771 2 * 3 >= 1 + 4 : std.standard.boolean via implicit ">=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 757..762 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 757..758 2 : universal_integer
-- CHECK-NEXT: 761..762 3 : universal_integer
-- CHECK-NEXT: 766..771 1 + 4 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 766..767 1 : universal_integer
-- CHECK-NEXT: 770..771 4 : universal_integer
-- CHECK-NEXT: 801..826 (1 + 2) * 3 >= 2 ** 3 - 1 : std.standard.boolean via implicit ">=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 801..812 (1 + 2) * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 801..808 (1 + 2) : universal_integer
-- CHECK-NEXT: 802..807 1 + 2 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 802..803 1 : universal_integer
-- CHECK-NEXT: 806..807 2 : universal_integer
-- CHECK-NEXT: 811..812 3 : universal_integer
-- CHECK-NEXT: 816..826 2 ** 3 - 1 : universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 816..822 2 ** 3 : universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- CHECK-NEXT: 816..817 2 : universal_integer
-- CHECK-NEXT: 821..822 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 825..826 1 : universal_integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant b0 : boolean := 1 + 2 = 3;
  constant b1 : boolean := 2 * 3 = 1 + 4;
  constant b2 : boolean := (1 + 2) * 3 = 2 ** 3 - 1;
  constant b3 : boolean := 1 + 2 /= 3;
  constant b4 : boolean := 2 * 3 /= 1 + 4;
  constant b5 : boolean := (1 + 2) * 3 /= 2 ** 3 - 1;
  constant b6 : boolean := 1 + 2 < 3;
  constant b7 : boolean := 2 * 3 < 1 + 4;
  constant b8 : boolean := (1 + 2) * 3 < 2 ** 3 - 1;
  constant b9 : boolean := 1 + 2 <= 3;
  constant b10 : boolean := 2 * 3 <= 1 + 4;
  constant b11 : boolean := (1 + 2) * 3 <= 2 ** 3 - 1;
  constant b12 : boolean := 1 + 2 > 3;
  constant b13 : boolean := 2 * 3 > 1 + 4;
  constant b14 : boolean := (1 + 2) * 3 > 2 ** 3 - 1;
  constant b15 : boolean := 1 + 2 >= 3;
  constant b16 : boolean := 2 * 3 >= 1 + 4;
  constant b17 : boolean := (1 + 2) * 3 >= 2 ** 3 - 1;
end;
