-- Types of another library are named by that library.
-- RUN: downto types util=pk.vhd t.vhd | FileCheck %s
-- CHECK: util.pk package pk.vhd
-- CHECK-NEXT: type util.pk.mode : enumeration (rd, wr)
-- CHECK-NEXT: implicit "=" [util.pk.mode, util.pk.mode return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [util.pk.mode, util.pk.mode return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [util.pk.mode, util.pk.mode return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [util.pk.mode, util.pk.mode return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [util.pk.mode, util.pk.mode return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [util.pk.mode, util.pk.mode return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [util.pk.mode, util.pk.mode return util.pk.mode]
-- CHECK-NEXT: implicit maximum [util.pk.mode, util.pk.mode return util.pk.mode]
-- CHECK-NEXT: implicit to_string [util.pk.mode return std.standard.string]
-- CHECK-NEXT: literal util.pk.rd : util.pk.mode
-- CHECK-NEXT: literal util.pk.wr : util.pk.mode
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT: constant work.p.m : util.pk.mode
-- CHECK-NOT: {{[a-z]}}
-- FILE: pk.vhd
package pk is
  type mode is (rd, wr);
end;
-- FILE: t.vhd
library util;
package p is
  constant m : util.pk.mode := util.pk.rd;
end;
