-- Predefined attributes of scalar types and subtypes (LRM 16.2.2) take
-- their result type from the prefix, or are INTEGER, BOOLEAN or STRING;
-- both reference tools accept every one.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 70..79 0 to 1000 : universal_integer range
-- CHECK-NEXT: 70..71 0 : universal_integer
-- CHECK-NEXT: 75..79 1000 : universal_integer
-- CHECK-NEXT: 94..101 1000 mm : work.p.dist
-- CHECK-NEXT: 135..145 0.0 to 8.0 : universal_real range
-- CHECK-NEXT: 135..138 0.0 : universal_real
-- CHECK-NEXT: 142..145 8.0 : universal_real
-- CHECK-NEXT: 180..186 1 to 7 : std.standard.integer range
-- CHECK-NEXT: 180..181 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 185..186 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 213..223 color'left : work.p.color attribute left
-- CHECK-NEXT: 252..262 small'high : std.standard.integer attribute high
-- CHECK-NEXT: 291..305 gain'ascending : std.standard.boolean attribute ascending
-- CHECK-NEXT: 333..351 color'image(green) : std.standard.string attribute image
-- CHECK-NEXT: 345..350 green : work.p.color via work.p.green
-- CHECK-NEXT: 378..397 color'value("blue") : work.p.color attribute value
-- CHECK-NEXT: 390..396 "blue" : std.standard.string
-- CHECK-NEXT: 426..441 color'pos(blue) : std.standard.integer (from universal_integer) attribute pos
-- CHECK-NEXT: 436..440 blue : work.p.color via work.p.blue
-- CHECK-NEXT: 467..478 dist'val(3) : work.p.dist attribute val
-- CHECK-NEXT: 476..477 3 : universal_integer
-- CHECK-NEXT: 505..520 color'succ(red) : work.p.color attribute succ
-- CHECK-NEXT: 516..519 red : work.p.color via work.p.red
-- CHECK-NEXT: 546..561 dist'pred(2 mm) : work.p.dist attribute pred
-- CHECK-NEXT: 556..560 2 mm : work.p.dist
-- CHECK-NEXT: 589..607 color'leftof(blue) : work.p.color attribute leftof
-- CHECK-NEXT: 602..606 blue : work.p.color via work.p.blue
-- CHECK-NEXT: 635..651 small'rightof(3) : std.standard.integer attribute rightof
-- CHECK-NEXT: 649..650 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 678..686 gain'low : work.p.gain attribute low
-- CHECK-NEXT: 715..730 gain'image(1.5) : std.standard.string attribute image
-- CHECK-NEXT: 726..729 1.5 : work.p.gain (from universal_real)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type color is (red, green, blue);
  type dist is range 0 to 1000 units mm; m = 1000 mm; end units;
  type gain is range 0.0 to 8.0;
  subtype small is integer range 1 to 7;
  constant c1 : color := color'left;
  constant c2 : integer := small'high;
  constant c3 : boolean := gain'ascending;
  constant c4 : string := color'image(green);
  constant c5 : color := color'value("blue");
  constant c6 : integer := color'pos(blue);
  constant c7 : dist := dist'val(3);
  constant c8 : color := color'succ(red);
  constant c9 : dist := dist'pred(2 mm);
  constant c10 : color := color'leftof(blue);
  constant c11 : small := small'rightof(3);
  constant c12 : gain := gain'low;
  constant c13 : string := gain'image(1.5);
end;
