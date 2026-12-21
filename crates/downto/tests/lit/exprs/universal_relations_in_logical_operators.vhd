-- Relations of universal expressions as operands of and, or and not
-- (LRM 9.3.6). Both reference tools accept them.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..70 (2 * 3 > 1 + 4) and (1 + 1 = 2) : std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- CHECK-NEXT: 39..54 (2 * 3 > 1 + 4) : std.standard.boolean
-- CHECK-NEXT: 40..53 2 * 3 > 1 + 4 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 40..45 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 40..41 2 : universal_integer
-- CHECK-NEXT: 44..45 3 : universal_integer
-- CHECK-NEXT: 48..53 1 + 4 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 48..49 1 : universal_integer
-- CHECK-NEXT: 52..53 4 : universal_integer
-- CHECK-NEXT: 59..70 (1 + 1 = 2) : std.standard.boolean
-- CHECK-NEXT: 60..69 1 + 1 = 2 : std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 60..65 1 + 1 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 60..61 1 : universal_integer
-- CHECK-NEXT: 64..65 1 : universal_integer
-- CHECK-NEXT: 68..69 2 : universal_integer
-- CHECK-NEXT: 98..125 2 * 3 > 1 + 4 or 1 + 1 /= 2 : std.standard.boolean via implicit "or" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- CHECK-NEXT: 98..111 2 * 3 > 1 + 4 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 98..103 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 98..99 2 : universal_integer
-- CHECK-NEXT: 102..103 3 : universal_integer
-- CHECK-NEXT: 106..111 1 + 4 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 106..107 1 : universal_integer
-- CHECK-NEXT: 110..111 4 : universal_integer
-- CHECK-NEXT: 115..125 1 + 1 /= 2 : std.standard.boolean via implicit "/=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 115..120 1 + 1 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 115..116 1 : universal_integer
-- CHECK-NEXT: 119..120 1 : universal_integer
-- CHECK-NEXT: 124..125 2 : universal_integer
-- CHECK-NEXT: 153..172 not (2 * 3 > 1 + 4) : std.standard.boolean via implicit "not" [std.standard.boolean] of std.standard.boolean
-- CHECK-NEXT: 157..172 (2 * 3 > 1 + 4) : std.standard.boolean
-- CHECK-NEXT: 158..171 2 * 3 > 1 + 4 : std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 158..163 2 * 3 : universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 158..159 2 : universal_integer
-- CHECK-NEXT: 162..163 3 : universal_integer
-- CHECK-NEXT: 166..171 1 + 4 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 166..167 1 : universal_integer
-- CHECK-NEXT: 170..171 4 : universal_integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant a : boolean := (2 * 3 > 1 + 4) and (1 + 1 = 2);
  constant b : boolean := 2 * 3 > 1 + 4 or 1 + 1 /= 2;
  constant c : boolean := not (2 * 3 > 1 + 4);
end;
